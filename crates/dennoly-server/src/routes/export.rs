//! What was paid, as a CSV file: salaries and delivery bills, month by
//! month, ready to add to a budget (Pennoly) or a spreadsheet.

use axum::extract::{Query, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use dennoly_core::Month;
use dennoly_core::money::format_indian;
use serde::Deserialize;
use sqlx::FromRow;

use super::helpers::this_month;
use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

/// One CSV cell. Text a spreadsheet would run as a formula (=, +, -, @,
/// tab, return) gets a leading apostrophe, so opening an export never runs
/// anything somebody typed into a name or a note.
pub fn csv_cell(raw: &str) -> String {
    let guarded = if raw.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{raw}") } else { raw.to_owned() };
    format!("\"{}\"", guarded.replace('"', "\"\""))
}

#[derive(FromRow)]
struct PaidRow {
    month: String,
    paid_on: String,
    kind: String,
    name: String,
    work: String,
    method: String,
    amount: i64,
    paid_by: Option<String>,
    vendor: Option<String>,
}

#[derive(Deserialize)]
pub struct ExportQuery {
    from: Option<String>,
    to: Option<String>,
}

fn month_or(raw: Option<&str>, default: Month) -> AppResult<Month> {
    match raw.map(str::trim).filter(|s| !s.is_empty()) {
        Some(m) => m.parse().map_err(|_| AppError::bad("months must look like 2026-11")),
        None => Ok(default),
    }
}

/// `?from=2026-01&to=2026-11` (default: the last twelve months).
pub async fn payments_csv(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<ExportQuery>) -> AppResult<Response> {
    let to = month_or(q.to.as_deref(), this_month())?;
    let from = month_or(q.from.as_deref(), to.plus_months(-11))?;
    if from > to {
        return Err(AppError::bad("the first month must come before the last"));
    }
    if from.months_until(to) > 120 {
        return Err(AppError::bad("export at most ten years at a time"));
    }
    let rows: Vec<PaidRow> = sqlx::query_as(
        "SELECT p.month, p.paid_on, 'Salary' AS kind, h.name, h.work, p.method, p.amount, u.display_name AS paid_by, NULL AS vendor
           FROM payouts p JOIN helpers h ON h.id = p.helper_id LEFT JOIN users u ON u.id = p.paid_by
          WHERE p.month >= ?1 AND p.month <= ?2
         UNION ALL
         SELECT d.month, d.paid_on, 'Delivery', i.name, i.kind, d.method, d.amount, u.display_name, i.vendor
           FROM delivery_payments d JOIN delivery_items i ON i.id = d.item_id LEFT JOIN users u ON u.id = d.paid_by
          WHERE d.month >= ?1 AND d.month <= ?2
         ORDER BY 1, 3 DESC, 4 COLLATE NOCASE",
    )
    .bind(from.to_string())
    .bind(to.to_string())
    .fetch_all(&state.db)
    .await?;
    // A byte-order mark, so Excel reads Hindi and Marathi names correctly.
    let mut out = String::from("\u{feff}Month,Paid on,Type,Name,Work or item,Vendor,Method,Amount,Paid by\r\n");
    for r in rows {
        let amount = format_indian(r.amount).replace(',', "");
        let cells = [r.month, r.paid_on, r.kind, r.name, r.work, r.vendor.unwrap_or_default(), r.method, amount, r.paid_by.unwrap_or_default()];
        out.push_str(&cells.iter().map(|c| csv_cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    let file = format!("dennoly-payments-{from}-to-{to}.csv");
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_owned()),
            (header::CONTENT_DISPOSITION, format!("attachment; filename=\"{file}\"")),
            (header::CACHE_CONTROL, "no-store".to_owned()),
        ],
        out,
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::csv_cell;

    #[test]
    fn cells_are_quoted_and_formulas_defused() {
        assert_eq!(csv_cell("Milk"), "\"Milk\"");
        assert_eq!(csv_cell("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_cell("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_cell("+91 98"), "\"'+91 98\"");
        assert_eq!(csv_cell("@SUM(A1)"), "\"'@SUM(A1)\"");
        assert_eq!(csv_cell("सुनीता"), "\"सुनीता\"");
    }
}
