use askama::Template;
use axum::{
    extract::{Path, State},
    response::{Html, Redirect},
};
use axum_extra::{headers, TypedHeader};

use super::base_url::base_url_from_host;
use super::error::RouteError;
use crate::filters;
use crate::state::AppState;
use serde::Deserialize;
use shared::model;
use shared::model::{Event, SearchItem};
use shared::queryable::Queryable;
use validator::Validate;

#[derive(Deserialize, Validate, Debug)]
#[allow(dead_code)]
pub struct EventParams {
    #[validate(range(min = 1, max = 20000))]
    id: Option<u32>,
}

#[derive(Template, Debug)]
#[template(path = "event.html")]
struct EventTemplate {
    pub event: Event,
    pub related: Option<Vec<SearchItem>>,
    pub current_event: Option<Event>, // TODO: remove this
    pub current_fosdem: shared::model::CurrentFosdem,
    pub canonical_url: String,
}

#[tracing::instrument]
pub async fn event_2025(Path(event_in_year_id): Path<u32>) -> Redirect {
    Redirect::permanent(&format!("/2025/event/{}/", event_in_year_id))
}

#[tracing::instrument(skip(state))]
pub async fn event(
    TypedHeader(host): TypedHeader<headers::Host>,
    State(state): State<AppState>,
    Path((year, event_in_year_id)): Path<(u32, u32)>,
) -> Result<Html<String>, RouteError> {
    // TODO: this is all a bit contorted, as InMemoryOpenAIQueryable should really natively support
    // finding related events, as opposed to us having to find by event.title in
    // `find_related_events`. Best thing is to move more of the responsibility into
    // `InMemoryOpenAIQueryable` out of here
    let base_url = base_url_from_host(&host.to_string())?;
    let event_id = model::EventId::new(year, event_in_year_id);
    let event = state
        .queryable
        .find_event_by_id(event_id)
        .await
        .map_err(RouteError::EventLookupFailed)?
        .ok_or(RouteError::EventNotFound(event_id))?;
    let related = state
        .queryable
        .find_related_events(&event.title, 10, None)
        .await
        .map_err(RouteError::RelatedEventsFailed)?;
    let page = EventTemplate {
        event,
        related: Some(related),
        current_event: None,
        current_fosdem: state.current_fosdem.clone(),
        canonical_url: format!("{}/{}/event/{}/", base_url, year, event_in_year_id),
    };
    let html = page.render().unwrap();
    Ok(Html(html))
}
