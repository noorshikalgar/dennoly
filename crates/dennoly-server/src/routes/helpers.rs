//! Helpers (the maid, the cook, the driver...) and the terms they are paid on.
//!
//! Everyone in the family sees the helpers; only an admin adds them or
//! changes their pay. Helpers are created with `PUT /helpers/{id}` (the app
//! makes the id), so a retried request never adds the same person twice.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use dennoly_core::attendance::{self, Mark, MonthDays};
use dennoly_core::helper::{self, Estimate};
use dennoly_core::{Month, PayKind, Terms, WeekOffs, Work, clean_label, clean_note, normalize_phone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use crate::auth::{self, AdminUser, CurrentUser};
use crate::db::{iso, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

// ---- shapes --------------------------------------------------------------------

#[derive(FromRow)]
struct HelperRow {
    id: String,
    name: String,
    work: String,
    phone: Option<String>,
    color: String,
    start_date: String,
    end_date: Option<String>,
    note: Option<String>,
    language: Option<String>,
    created_at: i64,
    updated_at: i64,
}

#[derive(FromRow)]
struct TermsRow {
    helper_id: String,
    from_month: String,
    pay_kind: String,
    amount: i64,
    week_offs: i64,
    paid_leaves: i64,
    extra_rate: Option<i64>,
}

#[derive(Serialize, Clone)]
pub struct TermsDto {
    from_month: Month,
    #[serde(flatten)]
    terms: Terms,
}

#[derive(Serialize)]
pub struct HelperDto {
    id: String,
    name: String,
    work: Work,
    phone: Option<String>,
    color: String,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    note: Option<String>,
    /// The language their slip is sent in (None: the sender's).
    language: Option<String>,
    /// Whether they work for the household in the month asked about.
    active: bool,
    /// The terms in force in that month (or, before they joined, their first).
    terms: TermsDto,
    /// What that month costs if nothing unusual happens.
    estimate: Estimate,
    /// That month's attendance, counted (exceptions only).
    days: MonthDays,
    /// Every change of terms, oldest first (only when asking for one helper).
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<Vec<TermsDto>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

fn parse_terms(row: &TermsRow) -> AppResult<(Month, Terms)> {
    let broken = || AppError::Internal(anyhow::anyhow!("stored terms for {} do not parse", row.helper_id));
    let month: Month = row.from_month.parse().map_err(|_| broken())?;
    Ok((
        month,
        Terms {
            pay_kind: PayKind::parse(&row.pay_kind).ok_or_else(broken)?,
            amount: row.amount,
            week_offs: WeekOffs(u8::try_from(row.week_offs).map_err(|_| broken())?),
            paid_leaves: u8::try_from(row.paid_leaves).map_err(|_| broken())?,
            extra_rate: row.extra_rate,
        },
    ))
}

pub(super) fn parse_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn to_dto(row: HelperRow, history: &[(Month, Terms)], month: Month, with_history: bool, marks: &[(NaiveDate, Mark)]) -> AppResult<HelperDto> {
    let broken = || AppError::Internal(anyhow::anyhow!("stored helper {} does not parse", row.id));
    let start = parse_date(&row.start_date).ok_or_else(broken)?;
    let end = row.end_date.as_deref().map(|e| parse_date(e).ok_or_else(broken)).transpose()?;
    // The terms in force that month; before they joined, their first.
    let (from_month, terms) = *history.iter().rev().find(|(m, _)| *m <= month).or(history.first()).ok_or_else(broken)?;
    let estimate = helper::estimate(month, start, end, &terms);
    let days = attendance::month_days(month, start, end, &terms, marks);
    let work = Work::parse(&row.work).ok_or_else(broken)?;
    Ok(HelperDto {
        id: row.id,
        work,
        name: row.name,
        phone: row.phone,
        color: row.color,
        start_date: start,
        end_date: end,
        note: row.note,
        language: row.language,
        active: estimate.employed_days > 0,
        terms: TermsDto { from_month, terms },
        estimate,
        days,
        history: with_history.then(|| history.iter().map(|(m, t)| TermsDto { from_month: *m, terms: *t }).collect()),
        created_at: iso(row.created_at),
        updated_at: iso(row.updated_at),
    })
}

const HELPER_COLUMNS: &str = "id, name, work, phone, color, start_date, end_date, note, language, created_at, updated_at";
const TERMS_COLUMNS: &str = "helper_id, from_month, pay_kind, amount, week_offs, paid_leaves, extra_rate";

pub(super) async fn history_of(db: impl sqlx::SqliteExecutor<'_>, id: &str) -> AppResult<Vec<(Month, Terms)>> {
    let rows: Vec<TermsRow> =
        sqlx::query_as(&format!("SELECT {TERMS_COLUMNS} FROM helper_terms WHERE helper_id = ? ORDER BY from_month"))
            .bind(id)
            .fetch_all(db)
            .await?;
    rows.iter().map(parse_terms).collect()
}

async fn load_one(state: &AppState, id: &str, month: Month) -> AppResult<HelperDto> {
    let row: HelperRow = sqlx::query_as(&format!("SELECT {HELPER_COLUMNS} FROM helpers WHERE id = ?"))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let history = history_of(&state.db, id).await?;
    let marks = super::attendance::marks_in(&state.db, month, Some(id)).await?.remove(id).unwrap_or_default();
    to_dto(row, &history, month, true, &marks)
}

pub(super) fn this_month() -> Month {
    Month::of(chrono::Local::now().date_naive())
}

#[derive(Deserialize)]
pub struct MonthQuery {
    month: Option<String>,
}

fn month_param(q: &MonthQuery) -> AppResult<Month> {
    match q.month.as_deref() {
        None | Some("") => Ok(this_month()),
        Some(s) => s.parse().map_err(|_| AppError::bad("month must look like 2026-11")),
    }
}

// ---- reading ---------------------------------------------------------------------

/// Every helper, with the terms and the estimate for `?month=` (default:
/// this month). Current helpers first, then those who left, by name.
pub async fn list(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Vec<HelperDto>>> {
    let month = month_param(&q)?;
    let rows: Vec<HelperRow> =
        sqlx::query_as(&format!("SELECT {HELPER_COLUMNS} FROM helpers ORDER BY name COLLATE NOCASE")).fetch_all(&state.db).await?;
    let terms: Vec<TermsRow> =
        sqlx::query_as(&format!("SELECT {TERMS_COLUMNS} FROM helper_terms ORDER BY from_month")).fetch_all(&state.db).await?;
    let mut marks = super::attendance::marks_in(&state.db, month, None).await?;
    let mut by_helper: HashMap<String, Vec<(Month, Terms)>> = HashMap::new();
    for t in &terms {
        by_helper.entry(t.helper_id.clone()).or_default().push(parse_terms(t)?);
    }
    let mut out = rows
        .into_iter()
        .map(|r| {
            let history = by_helper.remove(&r.id).unwrap_or_default();
            let marks = marks.remove(&r.id).unwrap_or_default();
            to_dto(r, &history, month, false, &marks)
        })
        .collect::<AppResult<Vec<_>>>()?;
    out.sort_by_key(|h| !h.active);
    Ok(Json(out))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<MonthQuery>,
) -> AppResult<Json<HelperDto>> {
    Ok(Json(load_one(&state, &id.to_string(), month_param(&q)?).await?))
}

// ---- writing (admin) -------------------------------------------------------------------

#[derive(Deserialize)]
pub struct TermsIn {
    pay_kind: String,
    amount: i64,
    #[serde(default)]
    week_offs: u8,
    #[serde(default)]
    paid_leaves: u8,
    extra_rate: Option<i64>,
}

impl TermsIn {
    fn checked(&self) -> AppResult<Terms> {
        let pay_kind = PayKind::parse(&self.pay_kind).ok_or_else(|| AppError::bad("pay is monthly or per visit"))?;
        Terms {
            pay_kind,
            amount: self.amount,
            week_offs: WeekOffs(self.week_offs),
            paid_leaves: self.paid_leaves,
            extra_rate: self.extra_rate,
        }
        .check()
        .map_err(AppError::bad)
    }
}

#[derive(Deserialize)]
pub struct HelperIn {
    name: String,
    work: String,
    phone: Option<String>,
    start_date: String,
    end_date: Option<String>,
    note: Option<String>,
    language: Option<String>,
    /// Needed when adding a helper; when editing one, it changes the terms
    /// they started on.
    terms: Option<TermsIn>,
}

/// A date a person could have joined or left: a real day, in a sane year.
fn checked_date(raw: &str, what: &str) -> AppResult<NaiveDate> {
    parse_date(raw)
        .filter(|d| Month::new(d.year(), d.month()).is_some())
        .ok_or_else(|| AppError::bad(format!("the {what} is not a date")))
}

async fn upsert_terms(tx: &mut sqlx::SqliteConnection, id: &str, month: Month, t: &Terms) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO helper_terms (helper_id, from_month, pay_kind, amount, week_offs, paid_leaves, extra_rate, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (helper_id, from_month) DO UPDATE SET pay_kind = excluded.pay_kind, amount = excluded.amount,
           week_offs = excluded.week_offs, paid_leaves = excluded.paid_leaves, extra_rate = excluded.extra_rate",
    )
    .bind(id)
    .bind(month.to_string())
    .bind(t.pay_kind.as_str())
    .bind(t.amount)
    .bind(i64::from(t.week_offs.0))
    .bind(i64::from(t.paid_leaves))
    .bind(t.extra_rate)
    .bind(now_ms())
    .execute(&mut *tx)
    .await?;
    Ok(())
}

/// Adds a helper (terms required) or changes one.
pub async fn put(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<HelperIn>,
) -> AppResult<Json<HelperDto>> {
    let id = id.to_string();
    let name = clean_label(&req.name, 60)?;
    let work = Work::parse(&req.work).ok_or_else(|| AppError::bad("unknown kind of work"))?;
    let phone = req.phone.as_deref().map(normalize_phone).transpose().map_err(AppError::bad)?.flatten();
    let note = clean_note(req.note.as_deref(), 500)?;
    let language = super::clean_language(req.language.as_deref())?;
    let start = checked_date(&req.start_date, "start date")?;
    let end = req.end_date.as_deref().filter(|e| !e.is_empty()).map(|e| checked_date(e, "end date")).transpose()?;
    if end.is_some_and(|e| e < start) {
        return Err(AppError::bad("the end date is before the start date"));
    }
    let terms = req.terms.as_ref().map(TermsIn::checked).transpose()?;
    let start_month = Month::of(start);
    let now = now_ms();

    let mut tx = state.db.begin().await?;
    let exists: Option<String> = sqlx::query_scalar("SELECT id FROM helpers WHERE id = ?").bind(&id).fetch_optional(&mut *tx).await?;
    if exists.is_none() {
        let terms = terms.ok_or_else(|| AppError::bad("a new helper needs their pay"))?;
        sqlx::query(
            "INSERT INTO helpers (id, name, work, phone, color, start_date, end_date, note, language, created_by, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&id)
        .bind(&name)
        .bind(work.as_str())
        .bind(&phone)
        .bind(auth::avatar_color(&id))
        .bind(start.to_string())
        .bind(end.map(|e| e.to_string()))
        .bind(&note)
        .bind(&language)
        .bind(&user.id)
        .bind(now)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        upsert_terms(&mut tx, &id, start_month, &terms).await?;
    } else {
        // Nothing that would change a paid month's slip.
        if let Some(paid) = super::money::latest_paid(&mut *tx, &id).await? {
            let (old_start, old_end): (String, Option<String>) =
                sqlx::query_as("SELECT start_date, end_date FROM helpers WHERE id = ?").bind(&id).fetch_one(&mut *tx).await?;
            let old_start = parse_date(&old_start).unwrap_or(start);
            let old_end = old_end.as_deref().and_then(parse_date);
            let touches = |a: NaiveDate| Month::of(a) <= paid;
            let far = NaiveDate::MAX;
            let start_moves = old_start != start && touches(old_start.min(start));
            let end_moves = old_end != end && touches(old_end.unwrap_or(far).min(end.unwrap_or(far)));
            let first = history_of(&mut *tx, &id).await?.first().copied();
            let pay_changes = terms.is_some_and(|t| first.is_some_and(|(m, f)| f != t && m <= paid));
            if start_moves || end_moves || pay_changes {
                return Err(super::money::locked());
            }
        }
        sqlx::query("UPDATE helpers SET name = ?, work = ?, phone = ?, start_date = ?, end_date = ?, note = ?, language = ?, updated_at = ? WHERE id = ?")
            .bind(&name)
            .bind(work.as_str())
            .bind(&phone)
            .bind(start.to_string())
            .bind(end.map(|e| e.to_string()))
            .bind(&note)
            .bind(&language)
            .bind(now)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
        // The first terms follow the start date.
        let months: Vec<Month> = history_of(&mut *tx, &id).await?.into_iter().map(|(m, _)| m).collect();
        let (dropped, moved) = helper::rebase_terms(&months, start_month);
        for m in dropped {
            sqlx::query("DELETE FROM helper_terms WHERE helper_id = ? AND from_month = ?").bind(&id).bind(m.to_string()).execute(&mut *tx).await?;
        }
        if let Some((from, to)) = moved {
            sqlx::query("UPDATE helper_terms SET from_month = ? WHERE helper_id = ? AND from_month = ?")
                .bind(to.to_string())
                .bind(&id)
                .bind(from.to_string())
                .execute(&mut *tx)
                .await?;
        }
        if let Some(t) = terms {
            upsert_terms(&mut tx, &id, start_month, &t).await?;
        }
    }
    tx.commit().await?;
    Ok(Json(load_one(&state, &id, this_month()).await?))
}

/// Removes a helper and everything about them. For mistakes: someone who
/// stops working keeps their history with an end date instead.
pub async fn remove(State(state): State<AppState>, _admin: AdminUser, Path(id): Path<Uuid>) -> AppResult<Json<serde_json::Value>> {
    let done = sqlx::query("DELETE FROM helpers WHERE id = ?").bind(id.to_string()).execute(&state.db).await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

pub(super) async fn helper_dates(state: &AppState, id: &str) -> AppResult<(NaiveDate, Option<NaiveDate>)> {
    let (start, end): (String, Option<String>) = sqlx::query_as("SELECT start_date, end_date FROM helpers WHERE id = ?")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound)?;
    let broken = || AppError::Internal(anyhow::anyhow!("stored dates of {id} do not parse"));
    Ok((parse_date(&start).ok_or_else(broken)?, end.map(|e| parse_date(&e).ok_or_else(broken)).transpose()?))
}

fn month_path(raw: &str) -> AppResult<Month> {
    raw.parse().map_err(|_| AppError::bad("month must look like 2026-11"))
}

/// A pay change from a month onwards (or a correction of that month's terms).
pub async fn put_terms(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path((id, month)): Path<(Uuid, String)>,
    Json(req): Json<TermsIn>,
) -> AppResult<Json<HelperDto>> {
    let id = id.to_string();
    let month = month_path(&month)?;
    let terms = req.checked()?;
    let (start, end) = helper_dates(&state, &id).await?;
    if month < Month::of(start) {
        return Err(AppError::bad("a pay change cannot start before the helper joined"));
    }
    if end.is_some_and(|e| month > Month::of(e)) {
        return Err(AppError::bad("a pay change cannot start after the helper left"));
    }
    if super::money::latest_paid(&state.db, &id).await?.is_some_and(|paid| month <= paid) {
        return Err(super::money::locked());
    }
    let mut conn = state.db.acquire().await?;
    upsert_terms(&mut conn, &id, month, &terms).await?;
    drop(conn);
    Ok(Json(load_one(&state, &id, this_month()).await?))
}

/// Undoes a pay change. The terms they started on cannot be removed, only changed.
pub async fn remove_terms(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path((id, month)): Path<(Uuid, String)>,
) -> AppResult<Json<HelperDto>> {
    let id = id.to_string();
    let month = month_path(&month)?;
    let (start, _) = helper_dates(&state, &id).await?;
    if month == Month::of(start) {
        return Err(AppError::bad("the pay they started on can be changed, not removed"));
    }
    if super::money::latest_paid(&state.db, &id).await?.is_some_and(|paid| month <= paid) {
        return Err(super::money::locked());
    }
    let done = sqlx::query("DELETE FROM helper_terms WHERE helper_id = ? AND from_month = ?")
        .bind(&id)
        .bind(month.to_string())
        .execute(&state.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(load_one(&state, &id, this_month()).await?))
}
