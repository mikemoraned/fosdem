use super::error::RouteError;
use crate::filters;
use crate::state::AppState;
use askama::Template;
use axum::extract::Path;
use axum::{extract::State, response::Html};
use shared::model::RoomId;
use shared::{model::Event, queryable::Queryable};

#[derive(Template, Debug)]
#[template(path = "room.html")]
struct RoomTemplate {
    room: RoomId,
    events: Vec<Event>,
    current_fosdem: shared::model::CurrentFosdem,
}

#[tracing::instrument(skip(state))]
pub async fn room(
    State(state): State<AppState>,
    Path(room): Path<RoomId>,
) -> Result<Html<String>, RouteError> {
    let all_events = state
        .queryable
        .load_all_events()
        .await
        .map_err(RouteError::EventsLoadFailed)?;
    if !all_events.iter().any(|e| e.room == room) {
        return Err(RouteError::RoomNotFound(room));
    }
    let mut events: Vec<Event> = all_events
        .into_iter()
        .filter(|e| e.room == room && e.year == state.current_fosdem.year)
        .collect();
    events.sort_by_key(|e| e.starting_time());
    let page = RoomTemplate {
        room,
        events,
        current_fosdem: state.current_fosdem.clone(),
    };
    let html = page.render()?;
    Ok(Html(html))
}
