//! Deliveries: items, their usual quantity and price over time, day changes,
//! pauses, the month's bill and paying it.
//!
//! An admin adds items, changes the usual or the price, and pays bills;
//! anyone in the family changes a day's quantity or pauses an item. A paid
//! month is locked like a helper's: nothing that would change its bill can
//! be edited until an admin reopens it.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use dennoly_core::delivery::{self, Bill, Item, Pause, PriceKind, Usual};
use dennoly_core::{Month, clean_label, clean_note, helper, normalize_phone};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use super::helpers::{parse_date, this_month};
use crate::auth::{AdminUser, CurrentUser};
use crate::db::{iso, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

const KINDS: [&str; 9] = ["milk", "curd", "newspaper", "ironing", "water", "flowers", "eggs", "bread", "other"];
const UNITS: [&str; 6] = ["litre", "kg", "packet", "piece", "can", "bunch"];

fn broken(what: &str) -> AppError {
    AppError::Internal(anyhow::anyhow!("stored {what} does not parse"))
}

fn locked() -> AppError {
    AppError::Conflict("that month is paid; reopen it to change it".into())
}

fn sane_date(raw: &str, what: &str) -> AppResult<NaiveDate> {
    parse_date(raw).filter(|d| Month::new(d.year(), 1).is_some()).ok_or_else(|| AppError::bad(format!("the {what} is not a date")))
}

fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

// ---- loading ---------------------------------------------------------------------------

#[derive(FromRow)]
struct ItemRow {
    id: String,
    name: String,
    kind: String,
    unit: String,
    vendor: Option<String>,
    vendor_phone: Option<String>,
    price_kind: String,
    start_date: String,
    end_date: Option<String>,
    note: Option<String>,
    language: Option<String>,
    updated_at: i64,
}

const ITEM_COLUMNS: &str = "id, name, kind, unit, vendor, vendor_phone, price_kind, start_date, end_date, note, language, updated_at";

/// Everything about one item that its bill needs.
pub(super) struct Loaded {
    row: ItemRow,
    start: NaiveDate,
    end: Option<NaiveDate>,
    price_kind: PriceKind,
    history: Vec<(NaiveDate, Usual)>,
    pauses: Vec<(String, Pause, Option<String>)>,
    changes: HashMap<NaiveDate, u32>,
}

impl Loaded {
    pub(super) fn bill(&self, month: Month) -> Bill {
        let pauses: Vec<Pause> = self.pauses.iter().map(|(_, p, _)| *p).collect();
        let item = Item { start: self.start, end: self.end, history: &self.history, pauses: &pauses, changes: &self.changes };
        delivery::bill(month, self.price_kind, &item)
    }

    fn day(&self, date: NaiveDate) -> delivery::Day {
        let pauses: Vec<Pause> = self.pauses.iter().map(|(_, p, _)| *p).collect();
        Item { start: self.start, end: self.end, history: &self.history, pauses: &pauses, changes: &self.changes }.day(date)
    }
}

pub(super) async fn load(db: &sqlx::SqlitePool, id: &str) -> AppResult<Loaded> {
    let row: ItemRow = sqlx::query_as(&format!("SELECT {ITEM_COLUMNS} FROM delivery_items WHERE id = ?"))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(AppError::NotFound)?;
    let history: Vec<(String, i64, i64, i64)> =
        sqlx::query_as("SELECT from_date, qty, days, price FROM delivery_usual WHERE item_id = ? ORDER BY from_date").bind(id).fetch_all(db).await?;
    let history = history
        .into_iter()
        .map(|(d, qty, days, price)| {
            Ok((
                parse_date(&d).ok_or_else(|| broken("usual"))?,
                Usual { qty: u32::try_from(qty).map_err(|_| broken("qty"))?, days: u8::try_from(days).map_err(|_| broken("days"))?, price },
            ))
        })
        .collect::<AppResult<Vec<_>>>()?;
    let pauses: Vec<(String, String, String, Option<String>)> =
        sqlx::query_as("SELECT id, from_date, to_date, note FROM delivery_pauses WHERE item_id = ? ORDER BY from_date").bind(id).fetch_all(db).await?;
    let pauses = pauses
        .into_iter()
        .map(|(pid, f, t, note)| {
            Ok((pid, Pause { from: parse_date(&f).ok_or_else(|| broken("pause"))?, to: parse_date(&t).ok_or_else(|| broken("pause"))? }, note))
        })
        .collect::<AppResult<Vec<_>>>()?;
    let days: Vec<(String, i64)> = sqlx::query_as("SELECT date, qty FROM delivery_days WHERE item_id = ?").bind(id).fetch_all(db).await?;
    let changes = days
        .into_iter()
        .map(|(d, q)| Ok((parse_date(&d).ok_or_else(|| broken("day"))?, u32::try_from(q).map_err(|_| broken("day"))?)))
        .collect::<AppResult<HashMap<_, _>>>()?;
    Ok(Loaded {
        start: parse_date(&row.start_date).ok_or_else(|| broken("item"))?,
        end: row.end_date.as_deref().map(|e| parse_date(e).ok_or_else(|| broken("item"))).transpose()?,
        price_kind: PriceKind::parse(&row.price_kind).ok_or_else(|| broken("item"))?,
        row,
        history,
        pauses,
        changes,
    })
}

async fn latest_paid(db: impl sqlx::SqliteExecutor<'_>, id: &str) -> AppResult<Option<Month>> {
    let m: Option<String> = sqlx::query_scalar("SELECT max(month) FROM delivery_payments WHERE item_id = ?").bind(id).fetch_one(db).await?;
    m.map(|m| m.parse().map_err(|_| broken("month"))).transpose()
}

async fn any_paid_between(db: impl sqlx::SqliteExecutor<'_>, id: &str, from: NaiveDate, to: NaiveDate) -> AppResult<bool> {
    let n: i64 = sqlx::query_scalar("SELECT count(*) FROM delivery_payments WHERE item_id = ? AND month >= ? AND month <= ?")
        .bind(id)
        .bind(Month::of(from).to_string())
        .bind(Month::of(to).to_string())
        .fetch_one(db)
        .await?;
    Ok(n > 0)
}

// ---- reading -----------------------------------------------------------------------------

#[derive(Serialize)]
pub struct UsualDto {
    from: NaiveDate,
    #[serde(flatten)]
    usual: Usual,
}

#[derive(Serialize)]
pub struct PauseDto {
    id: String,
    from: NaiveDate,
    to: NaiveDate,
    note: Option<String>,
}

#[derive(Serialize)]
pub struct TodayDto {
    date: NaiveDate,
    qty: u32,
    paused: bool,
    changed: bool,
}

#[derive(Serialize)]
pub struct PaymentDto {
    pub(super) amount: i64,
    paid_on: NaiveDate,
    method: String,
    paid_by: Option<String>,
    paid_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct DeliveryDto {
    id: String,
    name: String,
    kind: String,
    unit: String,
    vendor: Option<String>,
    vendor_phone: Option<String>,
    price_kind: PriceKind,
    start_date: NaiveDate,
    end_date: Option<NaiveDate>,
    note: Option<String>,
    /// The language the vendor's bill is sent in (None: the sender's).
    language: Option<String>,
    /// The usual in force today (or, before it starts, its first).
    usual: UsualDto,
    /// Today, for the Home screen (None when not active today).
    today: Option<TodayDto>,
    /// The asked month's bill (so far, for this month).
    bill: Bill,
    payment: Option<PaymentDto>,
    /// Only for one item: the history, pauses, and the month's day changes.
    #[serde(skip_serializing_if = "Option::is_none")]
    history: Option<Vec<UsualDto>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pauses: Option<Vec<PauseDto>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    changes: Option<Vec<(NaiveDate, u32)>>,
    updated_at: DateTime<Utc>,
}

/// The stored bill of a paid month, if it is paid.
pub(super) async fn payment_of(db: &sqlx::SqlitePool, id: &str, month: Month) -> AppResult<Option<(Bill, PaymentDto)>> {
    let row: Option<(i64, String, String, String, Option<String>, i64)> =
        sqlx::query_as("SELECT amount, paid_on, method, bill, paid_by, paid_at FROM delivery_payments WHERE item_id = ? AND month = ?")
            .bind(id)
            .bind(month.to_string())
            .fetch_optional(db)
            .await?;
    row.map(|(amount, paid_on, method, bill, paid_by, paid_at)| {
        Ok((
            serde_json::from_str(&bill).map_err(|_| broken("bill"))?,
            PaymentDto { amount, paid_on: parse_date(&paid_on).ok_or_else(|| broken("payment"))?, method, paid_by, paid_at: iso(paid_at) },
        ))
    })
    .transpose()
}

async fn to_dto(db: &sqlx::SqlitePool, l: Loaded, month: Month, detail: bool) -> AppResult<DeliveryDto> {
    let now = today();
    let (from, usual) = *l.history.iter().rev().find(|(f, _)| *f <= now).or(l.history.first()).ok_or_else(|| broken("usual"))?;
    let today_dto = match l.day(now) {
        delivery::Day::Inactive => None,
        delivery::Day::Paused => Some(TodayDto { date: now, qty: 0, paused: true, changed: false }),
        delivery::Day::Qty { qty, changed, .. } => Some(TodayDto { date: now, qty, paused: false, changed }),
    };
    let (bill, payment) = match payment_of(db, &l.row.id, month).await? {
        Some((bill, p)) => (bill, Some(p)),
        None => (l.bill(month), None),
    };
    let (history, pauses, changes) = if detail {
        let mut ch: Vec<(NaiveDate, u32)> = l.changes.iter().filter(|(d, _)| month.contains(**d)).map(|(d, q)| (*d, *q)).collect();
        ch.sort();
        (
            Some(l.history.iter().map(|(f, u)| UsualDto { from: *f, usual: *u }).collect()),
            Some(l.pauses.iter().map(|(id, p, note)| PauseDto { id: id.clone(), from: p.from, to: p.to, note: note.clone() }).collect()),
            Some(ch),
        )
    } else {
        (None, None, None)
    };
    Ok(DeliveryDto {
        id: l.row.id,
        name: l.row.name,
        kind: l.row.kind,
        unit: l.row.unit,
        vendor: l.row.vendor,
        vendor_phone: l.row.vendor_phone,
        price_kind: l.price_kind,
        start_date: l.start,
        end_date: l.end,
        note: l.row.note,
        language: l.row.language,
        usual: UsualDto { from, usual },
        today: today_dto,
        bill,
        payment,
        history,
        pauses,
        changes,
        updated_at: iso(l.row.updated_at),
    })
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

/// Every item, with the month's bill. Current items first, by name.
pub async fn list(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Vec<DeliveryDto>>> {
    let month = month_of(&q)?;
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM delivery_items ORDER BY (end_date IS NOT NULL AND end_date < date('now', 'localtime')), name COLLATE NOCASE",
    )
    .fetch_all(&state.db)
    .await?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let l = load(&state.db, &id).await?;
        out.push(to_dto(&state.db, l, month, false).await?);
    }
    Ok(Json(out))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: CurrentUser,
    Path(id): Path<Uuid>,
    Query(q): Query<MonthQuery>,
) -> AppResult<Json<DeliveryDto>> {
    let l = load(&state.db, &id.to_string()).await?;
    Ok(Json(to_dto(&state.db, l, month_of(&q)?, true).await?))
}

/// Every item's bill of a month (items active then).
pub async fn month_bills(State(state): State<AppState>, user: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Vec<DeliveryDto>>> {
    let month = month_of(&q)?;
    let all = list(State(state), user, Query(MonthQuery { month: Some(month.to_string()) })).await?.0;
    Ok(Json(all.into_iter().filter(|d| d.start_date <= month.last_day() && d.end_date.is_none_or(|e| e >= month.first_day())).collect()))
}

// ---- items and their usual (admin) ------------------------------------------------------

#[derive(Deserialize)]
pub struct UsualIn {
    qty: u32,
    days: u8,
    price: i64,
}

impl UsualIn {
    fn checked(&self) -> AppResult<Usual> {
        Usual { qty: self.qty, days: self.days, price: self.price }.check().map_err(AppError::bad)
    }
}

#[derive(Deserialize)]
pub struct ItemIn {
    name: String,
    kind: String,
    unit: String,
    vendor: Option<String>,
    vendor_phone: Option<String>,
    price_kind: String,
    start_date: String,
    end_date: Option<String>,
    note: Option<String>,
    language: Option<String>,
    /// Needed when adding; when editing, changes the usual it started with.
    usual: Option<UsualIn>,
}

async fn upsert_usual(conn: &mut sqlx::SqliteConnection, id: &str, from: NaiveDate, u: &Usual) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO delivery_usual (item_id, from_date, qty, days, price, created_at) VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT (item_id, from_date) DO UPDATE SET qty = excluded.qty, days = excluded.days, price = excluded.price",
    )
    .bind(id)
    .bind(from.to_string())
    .bind(i64::from(u.qty))
    .bind(i64::from(u.days))
    .bind(u.price)
    .bind(now_ms())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

pub async fn put(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path(id): Path<Uuid>,
    Json(req): Json<ItemIn>,
) -> AppResult<Json<DeliveryDto>> {
    let id = id.to_string();
    let name = clean_label(&req.name, 60)?;
    if !KINDS.contains(&req.kind.as_str()) {
        return Err(AppError::bad("unknown kind of delivery"));
    }
    if !UNITS.contains(&req.unit.as_str()) {
        return Err(AppError::bad("unknown unit"));
    }
    let price_kind = PriceKind::parse(&req.price_kind).ok_or_else(|| AppError::bad("a price is per unit or for the month"))?;
    let vendor = req.vendor.as_deref().map(str::trim).filter(|v| !v.is_empty()).map(|v| clean_label(v, 60)).transpose()?;
    let vendor_phone = req.vendor_phone.as_deref().map(normalize_phone).transpose().map_err(AppError::bad)?.flatten();
    let note = clean_note(req.note.as_deref(), 300)?;
    let language = super::clean_language(req.language.as_deref())?;
    let start = sane_date(&req.start_date, "start date")?;
    let end = req.end_date.as_deref().filter(|e| !e.is_empty()).map(|e| sane_date(e, "end date")).transpose()?;
    if end.is_some_and(|e| e < start) {
        return Err(AppError::bad("the end date is before the start date"));
    }
    let usual = req.usual.as_ref().map(UsualIn::checked).transpose()?;
    let now = now_ms();
    let mut tx = state.db.begin().await?;
    let old: Option<(String, Option<String>, String, String)> =
        sqlx::query_as("SELECT start_date, end_date, price_kind, unit FROM delivery_items WHERE id = ?").bind(&id).fetch_optional(&mut *tx).await?;
    match old {
        None => {
            let usual = usual.ok_or_else(|| AppError::bad("a new delivery needs its usual quantity and price"))?;
            sqlx::query(
                "INSERT INTO delivery_items (id, name, kind, unit, vendor, vendor_phone, price_kind, start_date, end_date, note, language, created_by, created_at, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(&id)
            .bind(&name)
            .bind(&req.kind)
            .bind(&req.unit)
            .bind(&vendor)
            .bind(&vendor_phone)
            .bind(price_kind.as_str())
            .bind(start.to_string())
            .bind(end.map(|e| e.to_string()))
            .bind(&note)
            .bind(&language)
            .bind(&user.id)
            .bind(now)
            .bind(now)
            .execute(&mut *tx)
            .await?;
            upsert_usual(&mut tx, &id, start, &usual).await?;
        }
        Some((old_start, old_end, old_kind, old_unit)) => {
            let history: Vec<(String, i64, i64, i64)> =
                sqlx::query_as("SELECT from_date, qty, days, price FROM delivery_usual WHERE item_id = ? ORDER BY from_date")
                    .bind(&id)
                    .fetch_all(&mut *tx)
                    .await?;
            let dates: Vec<NaiveDate> = history.iter().filter_map(|(d, ..)| parse_date(d)).collect();
            if let Some(paid) = latest_paid(&mut *tx, &id).await? {
                let old_start = parse_date(&old_start).unwrap_or(start);
                let old_end = old_end.as_deref().and_then(parse_date);
                let touches = |d: NaiveDate| Month::of(d) <= paid;
                let far = NaiveDate::MAX;
                let first = history.first().map(|(_, q, d, p)| Usual { qty: *q as u32, days: *d as u8, price: *p });
                if (old_start != start && touches(old_start.min(start)))
                    || (old_end != end && touches(old_end.unwrap_or(far).min(end.unwrap_or(far))))
                    || old_kind != price_kind.as_str()
                    // Quantities are kept in thousandths of the unit: a new unit would change old bills.
                    || old_unit != req.unit
                    || usual.is_some_and(|u| first.is_some_and(|f| f != u) && dates.first().is_some_and(|d| touches(*d)))
                {
                    return Err(locked());
                }
            }
            sqlx::query(
                "UPDATE delivery_items SET name = ?, kind = ?, unit = ?, vendor = ?, vendor_phone = ?, price_kind = ?, start_date = ?,
                 end_date = ?, note = ?, language = ?, updated_at = ? WHERE id = ?",
            )
            .bind(&name)
            .bind(&req.kind)
            .bind(&req.unit)
            .bind(&vendor)
            .bind(&vendor_phone)
            .bind(price_kind.as_str())
            .bind(start.to_string())
            .bind(end.map(|e| e.to_string()))
            .bind(&note)
            .bind(&language)
            .bind(now)
            .bind(&id)
            .execute(&mut *tx)
            .await?;
            let (dropped, moved) = helper::rebase_terms(&dates, start);
            for d in dropped {
                sqlx::query("DELETE FROM delivery_usual WHERE item_id = ? AND from_date = ?").bind(&id).bind(d.to_string()).execute(&mut *tx).await?;
            }
            if let Some((from, to)) = moved {
                sqlx::query("UPDATE delivery_usual SET from_date = ? WHERE item_id = ? AND from_date = ?")
                    .bind(to.to_string())
                    .bind(&id)
                    .bind(from.to_string())
                    .execute(&mut *tx)
                    .await?;
            }
            if let Some(u) = usual {
                upsert_usual(&mut tx, &id, start, &u).await?;
            }
        }
    }
    tx.commit().await?;
    let l = load(&state.db, &id).await?;
    Ok(Json(to_dto(&state.db, l, this_month(), true).await?))
}

pub async fn remove(State(state): State<AppState>, _admin: AdminUser, Path(id): Path<Uuid>) -> AppResult<Json<serde_json::Value>> {
    let done = sqlx::query("DELETE FROM delivery_items WHERE id = ?").bind(id.to_string()).execute(&state.db).await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(Json(json!({ "ok": true })))
}

/// A new usual quantity or price from a date onwards (or a correction of one).
pub async fn put_usual(
    State(state): State<AppState>,
    _admin: AdminUser,
    Path((id, date)): Path<(Uuid, String)>,
    Json(req): Json<UsualIn>,
) -> AppResult<Json<DeliveryDto>> {
    let id = id.to_string();
    let from = sane_date(&date, "date")?;
    let usual = req.checked()?;
    let l = load(&state.db, &id).await?;
    if from < l.start || l.end.is_some_and(|e| from > e) {
        return Err(AppError::bad("a change must start while the delivery is running"));
    }
    if latest_paid(&state.db, &id).await?.is_some_and(|paid| Month::of(from) <= paid) {
        return Err(locked());
    }
    let mut conn = state.db.acquire().await?;
    upsert_usual(&mut conn, &id, from, &usual).await?;
    drop(conn);
    let l = load(&state.db, &id).await?;
    Ok(Json(to_dto(&state.db, l, this_month(), true).await?))
}

pub async fn remove_usual(State(state): State<AppState>, _admin: AdminUser, Path((id, date)): Path<(Uuid, String)>) -> AppResult<Json<DeliveryDto>> {
    let id = id.to_string();
    let from = sane_date(&date, "date")?;
    let l = load(&state.db, &id).await?;
    if from == l.start {
        return Err(AppError::bad("what it started with can be changed, not removed"));
    }
    if latest_paid(&state.db, &id).await?.is_some_and(|paid| Month::of(from) <= paid) {
        return Err(locked());
    }
    let done = sqlx::query("DELETE FROM delivery_usual WHERE item_id = ? AND from_date = ?").bind(&id).bind(from.to_string()).execute(&state.db).await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    let l = load(&state.db, &id).await?;
    Ok(Json(to_dto(&state.db, l, this_month(), true).await?))
}

// ---- days and pauses (anyone) ---------------------------------------------------------------

#[derive(Deserialize)]
pub struct DayIn {
    qty: u32,
}

fn running_on(l: &Loaded, date: NaiveDate) -> AppResult<()> {
    if date < l.start || l.end.is_some_and(|e| date > e) {
        return Err(AppError::bad("the delivery is not running on that day"));
    }
    if (date - today()).num_days() > 90 {
        return Err(AppError::bad("a day can be changed at most 90 days ahead"));
    }
    Ok(())
}

/// A day's own quantity (0 = skipped).
pub async fn put_day(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, date)): Path<(Uuid, String)>,
    Json(req): Json<DayIn>,
) -> AppResult<Json<serde_json::Value>> {
    let id = id.to_string();
    let date = sane_date(&date, "day")?;
    let qty = delivery::check_qty(req.qty).map_err(AppError::bad)?;
    let l = load(&state.db, &id).await?;
    running_on(&l, date)?;
    if matches!(l.day(date), delivery::Day::Paused) {
        return Err(AppError::bad("the delivery is paused that day"));
    }
    if any_paid_between(&state.db, &id, date, date).await? {
        return Err(locked());
    }
    sqlx::query(
        "INSERT INTO delivery_days (item_id, date, qty, marked_by, marked_at) VALUES (?, ?, ?, ?, ?)
         ON CONFLICT (item_id, date) DO UPDATE SET qty = excluded.qty, marked_by = excluded.marked_by, marked_at = excluded.marked_at",
    )
    .bind(&id)
    .bind(date.to_string())
    .bind(i64::from(qty))
    .bind(&user.id)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "date": date, "qty": qty })))
}

/// Back to the usual quantity. Fine when there was nothing to clear (a retry).
pub async fn remove_day(State(state): State<AppState>, _user: CurrentUser, Path((id, date)): Path<(Uuid, String)>) -> AppResult<Json<serde_json::Value>> {
    let id = id.to_string();
    let date = sane_date(&date, "day")?;
    load(&state.db, &id).await?;
    if any_paid_between(&state.db, &id, date, date).await? {
        return Err(locked());
    }
    sqlx::query("DELETE FROM delivery_days WHERE item_id = ? AND date = ?").bind(&id).bind(date.to_string()).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}

#[derive(Deserialize)]
pub struct PauseIn {
    from: String,
    to: String,
    note: Option<String>,
}

pub async fn put_pause(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, pid)): Path<(Uuid, Uuid)>,
    Json(req): Json<PauseIn>,
) -> AppResult<Json<serde_json::Value>> {
    let (id, pid) = (id.to_string(), pid.to_string());
    let pause = Pause { from: sane_date(&req.from, "first day")?, to: sane_date(&req.to, "last day")? }.check().map_err(AppError::bad)?;
    let note = clean_note(req.note.as_deref(), 200)?;
    let l = load(&state.db, &id).await?;
    if pause.from < l.start || l.end.is_some_and(|e| pause.from > e) {
        return Err(AppError::bad("a pause starts while the delivery is running"));
    }
    if (pause.from - today()).num_days() > 365 {
        return Err(AppError::bad("a pause can start at most a year ahead"));
    }
    let owner: Option<(String, String, String)> =
        sqlx::query_as("SELECT item_id, from_date, to_date FROM delivery_pauses WHERE id = ?").bind(&pid).fetch_optional(&state.db).await?;
    if let Some((owner, of, ot)) = &owner {
        if *owner != id {
            return Err(AppError::Conflict("this already exists".into()));
        }
        let (of, ot) = (parse_date(of).ok_or_else(|| broken("pause"))?, parse_date(ot).ok_or_else(|| broken("pause"))?);
        if (of, ot) != (pause.from, pause.to) && any_paid_between(&state.db, &id, of.min(pause.from), ot.max(pause.to)).await? {
            return Err(locked());
        }
    } else if any_paid_between(&state.db, &id, pause.from, pause.to).await? {
        return Err(locked());
    }
    sqlx::query(
        "INSERT INTO delivery_pauses (id, item_id, from_date, to_date, note, created_by, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (id) DO UPDATE SET from_date = excluded.from_date, to_date = excluded.to_date, note = excluded.note",
    )
    .bind(&pid)
    .bind(&id)
    .bind(pause.from.to_string())
    .bind(pause.to.to_string())
    .bind(&note)
    .bind(&user.id)
    .bind(now_ms())
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "id": pid, "from": pause.from, "to": pause.to, "note": note })))
}

pub async fn remove_pause(State(state): State<AppState>, _user: CurrentUser, Path((id, pid)): Path<(Uuid, Uuid)>) -> AppResult<Json<serde_json::Value>> {
    let (id, pid) = (id.to_string(), pid.to_string());
    let row: Option<(String, String)> =
        sqlx::query_as("SELECT from_date, to_date FROM delivery_pauses WHERE id = ? AND item_id = ?").bind(&pid).bind(&id).fetch_optional(&state.db).await?;
    // Already gone is what was wanted (a retry from the outbox).
    let Some((f, t)) = row else { return Ok(Json(json!({ "ok": true }))) };
    if any_paid_between(&state.db, &id, parse_date(&f).ok_or_else(|| broken("pause"))?, parse_date(&t).ok_or_else(|| broken("pause"))?).await? {
        return Err(locked());
    }
    sqlx::query("DELETE FROM delivery_pauses WHERE id = ?").bind(&pid).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}

// ---- paying (admin) ----------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct PayIn {
    paid_on: String,
    method: String,
}

pub async fn pay(
    State(state): State<AppState>,
    AdminUser(user): AdminUser,
    Path((id, month)): Path<(Uuid, String)>,
    Json(req): Json<PayIn>,
) -> AppResult<Json<DeliveryDto>> {
    let id = id.to_string();
    let month: Month = month.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?;
    if !["cash", "upi", "bank"].contains(&req.method.as_str()) {
        return Err(AppError::bad("paid by cash, UPI or bank"));
    }
    let paid_on = parse_date(&req.paid_on).ok_or_else(|| AppError::bad("the date paid is not a date"))?;
    let now = today();
    if month > Month::of(now) {
        return Err(AppError::bad("a month can be paid once it has started"));
    }
    if paid_on < month.first_day() || paid_on > now {
        return Err(AppError::bad("the date paid must be in or after that month, and not in the future"));
    }
    let l = load(&state.db, &id).await?;
    if l.start > month.last_day() || l.end.is_some_and(|e| e < month.first_day()) {
        return Err(AppError::bad("the delivery was not running that month"));
    }
    if payment_of(&state.db, &id, month).await?.is_some() {
        return Err(AppError::Conflict("that month is already paid".into()));
    }
    let bill = l.bill(month);
    sqlx::query("INSERT INTO delivery_payments (item_id, month, amount, paid_on, method, bill, paid_by, paid_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(month.to_string())
        .bind(bill.total)
        .bind(paid_on.to_string())
        .bind(&req.method)
        .bind(serde_json::to_string(&bill).map_err(|e| AppError::Internal(e.into()))?)
        .bind(&user.id)
        .bind(now_ms())
        .execute(&state.db)
        .await?;
    let l = load(&state.db, &id).await?;
    Ok(Json(to_dto(&state.db, l, month, true).await?))
}

pub async fn reopen(State(state): State<AppState>, _admin: AdminUser, Path((id, month)): Path<(Uuid, String)>) -> AppResult<Json<DeliveryDto>> {
    let id = id.to_string();
    let month: Month = month.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?;
    let done = sqlx::query("DELETE FROM delivery_payments WHERE item_id = ? AND month = ?").bind(&id).bind(month.to_string()).execute(&state.db).await?;
    if done.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    let l = load(&state.db, &id).await?;
    Ok(Json(to_dto(&state.db, l, month, true).await?))
}

// ---- the year ------------------------------------------------------------------------------

#[derive(Serialize)]
pub struct YearMonth {
    month: Month,
    total: i64,
    units: u64,
    paid: bool,
}

#[derive(Serialize)]
pub struct YearDelivery {
    id: String,
    name: String,
    kind: String,
    unit: String,
    months: Vec<YearMonth>,
    total: i64,
    units: u64,
}

/// Each item running in `months`: its bill month by month (as paid, or as it stands).
pub(super) async fn year_rows(db: &sqlx::SqlitePool, months: &[Month]) -> AppResult<Vec<YearDelivery>> {
    let (Some(first), Some(last)) = (months.first(), months.last()) else { return Ok(vec![]) };
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM delivery_items WHERE start_date <= ? AND (end_date IS NULL OR end_date >= ?) ORDER BY name COLLATE NOCASE",
    )
    .bind(last.last_day().to_string())
    .bind(first.first_day().to_string())
    .fetch_all(db)
    .await?;
    let mut out = Vec::new();
    for id in ids {
        let l = load(db, &id).await?;
        let mut rows = Vec::new();
        for &m in months {
            if l.start > m.last_day() || l.end.is_some_and(|e| e < m.first_day()) {
                continue;
            }
            let (bill, paid) = match payment_of(db, &id, m).await? {
                Some((b, _)) => (b, true),
                None => (l.bill(m), false),
            };
            rows.push(YearMonth { month: m, total: bill.total, units: bill.units, paid });
        }
        out.push(YearDelivery {
            total: rows.iter().map(|r| r.total).sum(),
            units: rows.iter().map(|r| r.units).sum(),
            id,
            name: l.row.name,
            kind: l.row.kind,
            unit: l.row.unit,
            months: rows,
        });
    }
    Ok(out)
}
