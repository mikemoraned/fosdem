use askama::Template;
use axum::{extract::State, response::Html};

use shared::{model::Event, queryable::Queryable};

use super::error::RouteError;
use crate::filters;
use crate::state::AppState;

#[derive(Template, Debug)]
#[template(path = "bookmarks.html")]
struct BookmarksTemplate {
    events: Vec<Event>,
    current_event: Option<Event>, // TODO: remove this
    current_fosdem: shared::model::CurrentFosdem,
}

#[tracing::instrument(skip(state))]
pub async fn bookmarks(State(state): State<AppState>) -> Result<Html<String>, RouteError> {
    let mut events = state
        .queryable
        .load_all_events()
        .await
        .map_err(RouteError::EventsLoadFailed)?;
    events.sort_by_key(|e| e.starting_time());
    let page = BookmarksTemplate {
        events,
        current_event: None,
        current_fosdem: state.current_fosdem.clone(),
    };
    let html = page.render()?;
    Ok(Html(html))
}
