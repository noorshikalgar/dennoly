//! Attendance: the days that were not normal working days. Anyone in the
//! family can mark a day; marks are `PUT` and `DELETE` on the day itself, so
//! the offline outbox can send them again safely.

use std::collections::HashMap;

use axum::Json;
use axum::extract::{Path, Query, State};
use chrono::{DateTime, NaiveDate, Utc};
use dennoly_core::attendance::{self, Mark};
use dennoly_core::{Month, clean_note, helper};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sqlx::FromRow;
use uuid::Uuid;

use super::helpers::{helper_dates, history_of, parse_date, this_month};
use crate::auth::CurrentUser;
use crate::db::{iso, now_ms};
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(FromRow)]
struct MarkRow {
    helper_id: String,
    date: String,
    kind: String,
    note: Option<String>,
    marked_by: Option<String>,
    marked_at: i64,
}

#[derive(Serialize)]
pub struct MarkDto {
    helper_id: String,
    date: NaiveDate,
    kind: Mark,
    note: Option<String>,
    marked_by: Option<String>,
    marked_at: DateTime<Utc>,
}

fn to_dto(r: MarkRow) -> AppResult<MarkDto> {
    let broken = || AppError::Internal(anyhow::anyhow!("stored mark for {} does not parse", r.helper_id));
    Ok(MarkDto {
        date: parse_date(&r.date).ok_or_else(broken)?,
        kind: Mark::parse(&r.kind).ok_or_else(broken)?,
        helper_id: r.helper_id,
        note: r.note,
        marked_by: r.marked_by,
        marked_at: iso(r.marked_at),
    })
}

async fn rows_in(db: &sqlx::SqlitePool, month: Month, helper: Option<&str>) -> AppResult<Vec<MarkRow>> {
    Ok(sqlx::query_as(
        "SELECT helper_id, date, kind, note, marked_by, marked_at FROM attendance
         WHERE date >= ? AND date <= ? AND (?3 IS NULL OR helper_id = ?3) ORDER BY date",
    )
    .bind(month.first_day().to_string())
    .bind(month.last_day().to_string())
    .bind(helper)
    .fetch_all(db)
    .await?)
}

/// A month's marks by helper, for counting.
pub(super) async fn marks_in(
    db: &sqlx::SqlitePool,
    month: Month,
    helper: Option<&str>,
) -> AppResult<HashMap<String, Vec<(NaiveDate, Mark)>>> {
    let mut out: HashMap<String, Vec<(NaiveDate, Mark)>> = HashMap::new();
    for r in rows_in(db, month, helper).await? {
        let m = to_dto(r)?;
        out.entry(m.helper_id).or_default().push((m.date, m.kind));
    }
    Ok(out)
}

#[derive(Deserialize)]
pub struct MonthQuery {
    month: Option<String>,
    helper: Option<Uuid>,
}

/// Every mark of a month (`?month=`, default this month), optionally for one helper.
pub async fn list(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<MonthQuery>) -> AppResult<Json<Vec<MarkDto>>> {
    let month = match q.month.as_deref() {
        None | Some("") => this_month(),
        Some(s) => s.parse().map_err(|_| AppError::bad("month must look like 2026-11"))?,
    };
    let helper = q.helper.map(|h| h.to_string());
    let rows = rows_in(&state.db, month, helper.as_deref()).await?;
    Ok(Json(rows.into_iter().map(to_dto).collect::<AppResult<_>>()?))
}

#[derive(Deserialize)]
pub struct MarkIn {
    kind: String,
    note: Option<String>,
}

fn day_path(raw: &str) -> AppResult<NaiveDate> {
    parse_date(raw).filter(|d| Month::new(chrono::Datelike::year(d), 1).is_some()).ok_or_else(|| AppError::bad("the day must look like 2026-11-24"))
}

/// Marks a day absent, a half day, or extra.
pub async fn put(
    State(state): State<AppState>,
    user: CurrentUser,
    Path((id, day)): Path<(Uuid, String)>,
    Json(req): Json<MarkIn>,
) -> AppResult<Json<MarkDto>> {
    let id = id.to_string();
    let date = day_path(&day)?;
    let mark = Mark::parse(&req.kind).ok_or_else(|| AppError::bad("a day is absent, half or extra"))?;
    let note = clean_note(req.note.as_deref(), 200)?;
    let (start, end) = helper_dates(&state, &id).await?;
    let history = history_of(&state.db, &id).await?;
    let terms = helper::terms_for(&history, Month::of(date))
        .ok_or_else(|| AppError::bad("they did not work for the household on that day"))?;
    let today = chrono::Local::now().date_naive();
    attendance::check_mark(date, mark, start, end, terms.week_offs, today).map_err(AppError::bad)?;
    if super::money::is_paid(&state.db, &id, Month::of(date)).await? {
        return Err(super::money::locked());
    }
    let now = now_ms();
    sqlx::query(
        "INSERT INTO attendance (helper_id, date, kind, note, marked_by, marked_at) VALUES (?, ?, ?, ?, ?, ?)
         ON CONFLICT (helper_id, date) DO UPDATE SET kind = excluded.kind, note = excluded.note,
           marked_by = excluded.marked_by, marked_at = excluded.marked_at",
    )
    .bind(&id)
    .bind(date.to_string())
    .bind(mark.as_str())
    .bind(&note)
    .bind(&user.id)
    .bind(now)
    .execute(&state.db)
    .await?;
    Ok(Json(MarkDto { helper_id: id, date, kind: mark, note, marked_by: Some(user.id), marked_at: iso(now) }))
}

/// Back to a normal day. Clearing a day that has no mark is fine (a retry).
pub async fn remove(State(state): State<AppState>, _user: CurrentUser, Path((id, day)): Path<(Uuid, String)>) -> AppResult<Json<serde_json::Value>> {
    let id = id.to_string();
    let date = day_path(&day)?;
    helper_dates(&state, &id).await?;
    if super::money::is_paid(&state.db, &id, Month::of(date)).await? {
        return Err(super::money::locked());
    }
    sqlx::query("DELETE FROM attendance WHERE helper_id = ? AND date = ?").bind(&id).bind(date.to_string()).execute(&state.db).await?;
    Ok(Json(json!({ "ok": true })))
}
