use axum::{
    extract::{Path, State},
    response::Redirect,
};
use rand::seq::IteratorRandom;
use shared::queryable::Queryable;

use super::error::RouteError;
use crate::state::AppState;

#[tracing::instrument(skip(state))]
pub async fn random(
    State(state): State<AppState>,
    Path(year): Path<u32>,
) -> Result<Redirect, RouteError> {
    let all_events = state
        .queryable
        .load_all_events()
        .await
        .map_err(RouteError::EventsLoadFailed)?;

    let event = all_events
        .into_iter()
        .filter(|e| e.year == year)
        .choose(&mut rand::rng())
        .ok_or(RouteError::NoEventsInYear(year))?;

    Ok(Redirect::temporary(&format!(
        "/{}/event/{}/",
        event.id.year(),
        event.id.event_in_year()
    )))
}
