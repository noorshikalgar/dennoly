//! Helpers' money: advances, loans, bonuses and deductions; the month's
//! slip; and paying it. Only an admin changes money; everyone sees slips.
//!
//! A paid month is locked: its slip is stored as it was, and anything that
//! would change it (that month's attendance, pay terms, money) is refused
//! until an admin reopens the month.

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use dennoly_core::settle::{self, MoneyItem, MoneyKind, Slip};
use dennoly_core::{Month, attendance, clean_note, helper};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use super::helpers::{helper_dates, history_of, parse_date, this_month};
use crate::auth::{AdminUser, CurrentUser};
use crate::db::{iso, new_id, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub(super) fn locked() -> AppError {
    AppError::Conflict("that month is paid; reopen it to change it".into())
}

/// The latest paid month of a helper, if any.
pub(super) async fn latest_paid(db: impl sqlx::SqliteExecutor<'_>, helper: &str) -> AppResult<Option<Month>> {
    let m: Option<String> = sqlx::query_scalar("SELECT max(month) FROM payouts WHERE helper_id = ?").bind(helper).fetch_one(db).await?;
    m.map(|m| m.parse().map_err(|_| AppError::Internal(anyhow::anyhow!("stored month {m} does not parse")))).transpose()
}

pub(super) async fn is_paid(db: impl sqlx::SqliteExecutor<'_>, helper: &str, month: Month) -> AppResult<bool> {
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM payouts WHERE helper_id = ? AND month = ?")
        .bind(helper)
        .bind(month.to_string())
        .fetch_one(db)
        .await?;
    Ok(n > 0)
}

/// Whether any month from `from` to `to` (inclusive) is paid.
async fn any_paid_between(db: impl sqlx::SqliteExecutor<'_>, helper: &str, from: Month, to: Month) -> AppResult<bool> {
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM payouts WHERE helper_id = ? AND month >= ? AND month <= ?")
        .bind(helper)
        .bind(from.to_string())
        .bind(to.to_string())
        .fetch_one(db)
        .await?;
    Ok(n > 0)
}

// ---- money items ----------------------------------------------------------------------

#[derive(FromRow)]
struct MoneyRow {
    id: String,
    date: String,
    kind: String,
    amount: i64,
    month: String,
    instalment: i64,
    note: Option<String>,
}

fn parse_item(r: MoneyRow) -> AppResult<MoneyItem> {
    let broken = || AppError::Internal(anyhow::anyhow!("stored money {} does not parse", r.id));
    Ok(MoneyItem {
        date: parse_date(&r.date).ok_or_else(broken)?,
        kind: MoneyKind::parse(&r.kind).ok_or_else(broken)?,
        month: r.month.parse().map_err(|_| broken())?,
        amount: r.amount,
        instalment: r.instalment,
        note: r.note,
        id: r.id,
    })
}

async fn items_of(db: impl sqlx::SqliteExecutor<'_>, helper: &str) -> AppResult<Vec<MoneyItem>> {
    let rows: Vec<MoneyRow> =
        sqlx::query_as("SELECT id, date, kind, amount, month, instalment, note FROM helper_money WHERE helper_id = ? ORDER BY date, created_at")
            .bind(helper)
            .fetch_all(db)
            .await?;
    rows.into_iter().map(parse_item).collect()
}

#[derive(Serialize)]
pub struct MoneyDto {
    #[serde(flatten)]
    item: MoneyItem,
    /// Advances and loans: still to come back after this month.
    remaining: i64,
    /// The last month it counts in.
    last_month: Month,
}

fn money_dto(item: MoneyItem) -> MoneyDto {
    let now = this_month();
    MoneyDto { remaining: item.remaining_after(now), last_month: item.last_month(), item }
}

pub async fn list(State(state): State<AppState>, _user: CurrentUser, Path(id): Path<Uuid>) -> AppResult<Json<Vec<MoneyDto>>> {
    let id = id.to_string();
    helper_dates(&state, &id).await?;
    Ok(Json(items_of(&state.db, &id).await?.into_iter().map(money_dto).collect()))
}

#[derive(Deserialize)]
pub struct MoneyIn {
    kind: String,
    date: String,
    amount: i64,
    /// The month it counts in (default: the month of the date).
    month: Option<String>,
    /// Loans only.
    instalment: Option<i64>,
    note: Option<String>,
}

pub async fn put(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path((id, mid)): Path<(Uuid, Uuid)>,
    Json(req): Json<MoneyIn>,
) -> AppResult<Json<MoneyDto>> {
    let (id, mid) = (id.to_string(), mid.to_string());
    let kind = MoneyKind::parse(&req.kind).ok_or_else(|| AppError::bad("money is an advance, loan, bonus or deduction"))?;
    let date = parse_date(&req.date)
        .filter(|d| Month::new(d.year(), 1).is_some())
        .ok_or_else(|| AppError::bad("the date is not a date"))?;
    let month = match req.month.as_deref() {
        None | Some("") => Month::of(date),
        Some(s) => s.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?,
    };
    if month < Month::of(date) || month > Month::of(date).plus_months(12) {
        return Err(AppError::bad("it counts from the month it was given, or up to a year later"));
    }
    let instalment = if kind == MoneyKind::Loan {
        req.instalment.ok_or_else(|| AppError::bad("a loan needs a monthly instalment"))?
    } else {
        req.amount
    };
    let item = MoneyItem { id: mid.clone(), date, kind, amount: req.amount, month, instalment, note: clean_note(req.note.as_deref(), 200)? };
    item.check().map_err(AppError::bad)?;
    let (start, end) = helper_dates(&state, &id).await?;
    if date < start || end.is_some_and(|e| date > e) {
        return Err(AppError::bad("they did not work for the household on that date"));
    }

    let mut tx = state.db.begin().await?;
    let owner: Option<String> = sqlx::query_scalar("SELECT helper_id FROM helper_money WHERE id = ?").bind(&mid).fetch_optional(&mut *tx).await?;
    if owner.as_ref().is_some_and(|o| *o != id) {
        // Another helper's money: never moved over by reusing its id.
        return Err(AppError::Conflict("this already exists".into()));
    }
    let now = now_ms();
    if owner.is_some() {
        let row: MoneyRow = sqlx::query_as("SELECT id, date, kind, amount, month, instalment, note FROM helper_money WHERE id = ?")
            .bind(&mid)
            .fetch_one(&mut *tx)
            .await?;
        let before = parse_item(row)?;
        let same_money = MoneyItem { note: before.note.clone(), ..item.clone() } == before;
        if !same_money {
            let from = before.month.min(item.month);
            let to = before.last_month().max(item.last_month());
            if any_paid_between(&mut *tx, &id, from, to).await? {
                return Err(locked());
            }
        }
        sqlx::query("UPDATE helper_money SET date = ?, kind = ?, amount = ?, month = ?, instalment = ?, note = ?, updated_at = ? WHERE id = ?")
            .bind(date.to_string())
            .bind(kind.as_str())
            .bind(item.amount)
            .bind(month.to_string())
            .bind(instalment)
            .bind(&item.note)
            .bind(now)
            .bind(&mid)
            .execute(&mut *tx)
            .await?;
    } else {
        if any_paid_between(&mut *tx, &id, item.month, item.last_month()).await? {
            return Err(locked());
        }
        sqlx::query(
            "INSERT INTO helper_money (id, helper_id, date, kind, amount, month, instalment, note, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&mid)
        .bind(&id)
        .bind(date.to_string())
        .bind(kind.as_str())
        .bind(item.amount)
        .bind(month.to_string())
        .bind(instalment)
        .bind(&item.note)
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    Ok(Json(money_dto(item)))
}

pub async fn remove(State(state): State<AppState>, _admin: AdminUser, Path((id, mid)): Path<(Uuid, Uuid)>) -> AppResult<Json<serde_json::Value>> {
    let (id, mid) = (id.to_string(), mid.to_string());
    let row: MoneyRow = sqlx::query_as("SELECT id, date, kind, amount, month, instalment, note FROM helper_money WHERE id = ? AND helper_id = ?")
        .bind(&mid)
        .bind(&id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let item = parse_item(row)?;
    if any_paid_between(&state.db, &id, item.month, item.last_month()).await? {
        return Err(locked());
    }
    sqlx::query("DELETE FROM helper_money WHERE id = ?").bind(&mid).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}

// ---- slips -------------------------------------------------------------------------------

#[derive(Serialize)]
pub struct PayoutDto {
    pub(super) amount: i64,
    paid_on: NaiveDate,
    method: String,
    paid_by: Option<String>,
    paid_at: DateTime<Utc>,
    /// The advance made of what was still owed, if any.
    carried: Option<i64>,
}

#[derive(Serialize)]
pub struct SlipDto {
    helper_id: String,
    pub(super) slip: Slip,
    pub(super) payout: Option<PayoutDto>,
}

#[derive(FromRow)]
struct PayoutRow {
    amount: i64,
    paid_on: String,
    method: String,
    slip: String,
    paid_by: Option<String>,
    paid_at: i64,
    carried: Option<i64>,
}

/// The slip of a month as it stands (or as it was paid).
pub(super) async fn slip_of(state: &AppState, id: &str, month: Month) -> AppResult<SlipDto> {
    let paid: Option<PayoutRow> = sqlx::query_as(
        "SELECT p.amount, p.paid_on, p.method, p.slip, p.paid_by, p.paid_at, m.amount AS carried
         FROM payouts p LEFT JOIN helper_money m ON m.id = p.carried_id WHERE p.helper_id = ? AND p.month = ?",
    )
    .bind(id)
    .bind(month.to_string())
    .fetch_optional(&state.db)
    .await?;
    if let Some(p) = paid {
        let broken = || AppError::Internal(anyhow::anyhow!("stored payout of {id} does not parse"));
        return Ok(SlipDto {
            helper_id: id.to_string(),
            slip: serde_json::from_str(&p.slip).map_err(|_| broken())?,
            payout: Some(PayoutDto {
                amount: p.amount,
                paid_on: parse_date(&p.paid_on).ok_or_else(broken)?,
                method: p.method,
                paid_by: p.paid_by,
                paid_at: iso(p.paid_at),
                carried: p.carried,
            }),
        });
    }
    Ok(SlipDto { helper_id: id.to_string(), slip: compute(state, id, month).await?, payout: None })
}

async fn compute(state: &AppState, id: &str, month: Month) -> AppResult<Slip> {
    let (start, end) = helper_dates(state, id).await?;
    if helper::employed_days(month, start, end) == 0 {
        return Err(AppError::bad("they did not work for the household that month"));
    }
    let history = history_of(&state.db, id).await?;
    let terms = *helper::terms_for(&history, month).or(history.first().map(|(_, t)| t)).ok_or(AppError::NotFound)?;
    let marks = super::attendance::marks_in(&state.db, month, Some(id)).await?.remove(id).unwrap_or_default();
    let days = attendance::month_days(month, start, end, &terms, &marks);
    let money = items_of(&state.db, id).await?;
    let last = end.is_some_and(|e| Month::of(e) == month);
    Ok(settle::slip(month, &terms, days, &money, last))
}

#[derive(Deserialize)]
pub struct MonthQuery {
    month: Option<String>,
}

fn month_of(q: &MonthQuery) -> AppResult<Month> {
    match q.month.as_deref() {
        None | Some("") => Ok(this_month()),
        Some(s) => s.parse().map_err(|_| AppError::bad("month must look like 2026-11")),
    }
}

pub async fn get_slip(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<MonthQuery>,
) -> AppResult<Json<SlipDto>> {
    Ok(Json(slip_of(&state, &id.to_string(), month_of(&q)?).await?))
}

/// Every slip of a month: everyone who worked for the household then.
pub async fn month_slips(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Vec<SlipDto>>> {
    let month = month_of(&q)?;
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM helpers WHERE start_date <= ? AND (end_date IS NULL OR end_date >= ?) ORDER BY name COLLATE NOCASE",
    )
    .bind(month.last_day().to_string())
    .bind(month.first_day().to_string())
    .fetch_all(&state.db)
    .await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        out.push(slip_of(&state, &id, month).await?);
    }
    Ok(Json(out))
}

#[derive(Deserialize)]
pub struct PayIn {
    paid_on: String,
    method: String,
}

/// Marks a month paid: the slip is stored as it stands, and the month locks.
pub async fn pay(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path((id, month)): Path<(Uuid, String)>,
    Json(req): Json<PayIn>,
) -> AppResult<Json<SlipDto>> {
    let id = id.to_string();
    let month: Month = month.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?;
    if !["cash", "upi", "bank"].contains(&req.method.as_str()) {
        return Err(AppError::bad("paid by cash, UPI or bank"));
    }
    let paid_on = parse_date(&req.paid_on).ok_or_else(|| AppError::bad("the date paid is not a date"))?;
    let today = chrono::Local::now().date_naive();
    if month > Month::of(today) {
        return Err(AppError::bad("a month can be paid once it has started"));
    }
    if paid_on < month.first_day() || paid_on > today {
        return Err(AppError::bad("the date paid must be in or after that month, and not in the future"));
    }
    if is_paid(&state.db, &id, month).await? {
        return Err(AppError::Conflict("that month is already paid".into()));
    }
    let slip = compute(&state, &id, month).await?;
    let (_, end) = helper_dates(&state, &id).await?;
    let leaving = end.is_some_and(|e| Month::of(e) == month);
    let mut tx = state.db.begin().await?;
    let now = now_ms();
    // More came off than was earned: what is still owed becomes an advance
    // that comes back next month (unless this is their last month: then
    // the slip just says what they still owe).
    let carried_id = if slip.total < 0 && !leaving {
        let cid = new_id();
        sqlx::query(
            "INSERT INTO helper_money (id, helper_id, date, kind, amount, month, instalment, note, created_by, created_at, updated_at)
             VALUES (?, ?, ?, 'advance', ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&cid)
        .bind(&id)
        .bind(paid_on.to_string())
        .bind(-slip.total)
        .bind(month.next().to_string())
        .bind(-slip.total)
        .bind(format!("Carried from {month}"))
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        Some(cid)
    } else {
        None
    };
    sqlx::query(
        "INSERT INTO payouts (helper_id, month, amount, paid_on, method, slip, carried_id, paid_by, paid_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(month.to_string())
    .bind(slip.total.max(0))
    .bind(paid_on.to_string())
    .bind(&req.method)
    .bind(serde_json::to_string(&slip).map_err(|e| AppError::Internal(e.into()))?)
    .bind(&carried_id)
    .bind(&user.id)
    .bind(now)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Json(slip_of(&state, &id, month).await?))
}

/// Reopens a paid month (a mistake, a late correction). The advance carried
/// from it, if any, goes too, unless something already depends on it.
pub async fn reopen(State(state): State<AppState>, _admin: AdminUser, Path((id, month)): Path<(Uuid, String)>) -> AppResult<Json<SlipDto>> {
    let id = id.to_string();
    let month: Month = month.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?;
    let carried: Option<Option<String>> = sqlx::query_scalar("SELECT carried_id FROM payouts WHERE helper_id = ? AND month = ?")
        .bind(&id)
        .bind(month.to_string())
        .fetch_optional(&state.db)
        .await?;
    let carried = carried.ok_or(AppError::NotFound)?;
    if carried.is_some() && is_paid(&state.db, &id, month.next()).await? {
        return Err(AppError::Conflict("the next month is paid too; reopen it first".into()));
    }
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM payouts WHERE helper_id = ? AND month = ?").bind(&id).bind(month.to_string()).execute(&mut *tx).await?;
    if let Some(cid) = carried {
        sqlx::query("DELETE FROM helper_money WHERE id = ?").bind(cid).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Json(slip_of(&state, &id, month).await?))
}

// ---- the year ------------------------------------------------------------------------------

#[derive(Serialize)]
pub struct YearMonth {
    month: Month,
    total: i64,
    paid: bool,
    absent: u32,
    half: u32,
    extra: u32,
}

#[derive(Serialize)]
pub struct YearHelper {
    id: String,
    name: String,
    color: String,
    months: Vec<YearMonth>,
    /// What the slips add up to (paid ones as paid, open ones as they stand).
    total: i64,
    paid: i64,
    absent: u32,
    half: u32,
    extra: u32,
}

/// Everyone who worked in `months`: their slip month by month.
pub(super) async fn year_rows(state: &AppState, months: &[Month]) -> AppResult<Vec<YearHelper>> {
    let (Some(first), Some(last)) = (months.first(), months.last()) else { return Ok(vec![]) };
    let rows: Vec<(String, String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, name, color, start_date, end_date FROM helpers WHERE start_date <= ? AND (end_date IS NULL OR end_date >= ?)
         ORDER BY name COLLATE NOCASE",
    )
    .bind(last.last_day().to_string())
    .bind(first.first_day().to_string())
    .fetch_all(&state.db)
    .await?;
    let mut out = Vec::new();
    for (id, name, color, start, end) in rows {
        let start = parse_date(&start).ok_or_else(|| AppError::Internal(anyhow::anyhow!("stored helper does not parse")))?;
        let end = end.as_deref().and_then(parse_date);
        let mut ms = Vec::new();
        for &m in months {
            if dennoly_core::helper::employed_days(m, start, end) == 0 {
                continue;
            }
            let s = slip_of(state, &id, m).await?;
            ms.push(YearMonth {
                month: m,
                total: s.payout.as_ref().map_or(s.slip.total, |p| p.amount),
                paid: s.payout.is_some(),
                absent: s.slip.days.absent,
                half: s.slip.days.half,
                extra: s.slip.days.extra,
            });
        }
        out.push(YearHelper {
            total: ms.iter().map(|m| m.total).sum(),
            paid: ms.iter().filter(|m| m.paid).map(|m| m.total).sum(),
            absent: ms.iter().map(|m| m.absent).sum(),
            half: ms.iter().map(|m| m.half).sum(),
            extra: ms.iter().map(|m| m.extra).sum(),
            id,
            name,
            color,
            months: ms,
        });
    }
    Ok(out)
}
