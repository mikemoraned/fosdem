use askama::Template;
use axum::{
    extract::{Path, State},
    response::{Html, Redirect},
};

use planning::timetable::Timetable;
use shared::queryable::Queryable;

use super::error::RouteError;
use crate::filters;
use crate::state::AppState;

#[tracing::instrument(skip(state))]
pub async fn next_redirect(State(state): State<AppState>) -> Redirect {
    let year = state.current_fosdem.year;
    Redirect::temporary(&format!("/{}/timetable/", year))
}

#[derive(Template, Debug)]
#[template(path = "timetables.html")]
struct TimetablesTemplate {
    timetables: Vec<Timetable>,
    current_fosdem: shared::model::CurrentFosdem,
}

#[tracing::instrument(skip(state))]
pub async fn timetable(
    State(state): State<AppState>,
    Path(year): Path<u32>,
) -> Result<Html<String>, RouteError> {
    let all_events = state
        .queryable
        .load_all_events()
        .await
        .map_err(RouteError::EventsLoadFailed)?;

    let events_for_year: Vec<_> = all_events.into_iter().filter(|e| e.year == year).collect();

    let timetables = planning::allocation::allocate(&events_for_year)?;

    let page = TimetablesTemplate {
        timetables,
        current_fosdem: state.current_fosdem.clone(),
    };
    let html = page.render()?;
    Ok(Html(html))
}
