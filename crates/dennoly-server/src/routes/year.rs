//! A year at a glance: each helper's months (pay, leave, extras) and each
//! delivery's months (bill, quantity). Months still to come are left out.

use axum::Json;
use axum::extract::{Query, State};
use dennoly_core::Month;
use serde::{Deserialize, Serialize};

use super::helpers::this_month;
use crate::auth::CurrentUser;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Deserialize)]
pub struct YearQuery {
    year: Option<i32>,
}

#[derive(Serialize)]
pub struct YearDto {
    year: i32,
    months: Vec<Month>,
    helpers: Vec<super::money::YearHelper>,
    deliveries: Vec<super::deliveries::YearDelivery>,
}

pub async fn year(State(state): State<AppState>, _user: CurrentUser, Query(q): Query<YearQuery>) -> AppResult<Json<YearDto>> {
    let now = this_month();
    let year = q.year.unwrap_or(now.year());
    if Month::new(year, 1).is_none() || year > now.year() {
        return Err(AppError::bad("pick a year up to this one"));
    }
    let months: Vec<Month> = (1..=12).filter_map(|m| Month::new(year, m)).filter(|m| *m <= now).collect();
    Ok(Json(YearDto {
        helpers: super::money::year_rows(&state, &months).await?,
        deliveries: super::deliveries::year_rows(&state.db, &months).await?,
        year,
        months,
    }))
}
