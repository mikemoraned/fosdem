use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use planning::allocation::AllocationError;
use shared::model::{EventId, RoomId};
use shared::queryable::QueryError;
use thiserror::Error;

use super::base_url::HostNotAllowed;
use super::sitemap::SitemapError;

#[derive(Debug, Error)]
pub enum RouteError {
    #[error(transparent)]
    HostNotAllowed(#[from] HostNotAllowed),
    #[error("no event {0}")]
    EventNotFound(EventId),
    #[error("failed to look up an event")]
    EventLookupFailed(#[source] QueryError),
    #[error("failed to find related events")]
    RelatedEventsFailed(#[source] QueryError),
    #[error("failed to load the events")]
    EventsLoadFailed(#[source] QueryError),
    #[error("no events in {0}")]
    NoEventsInYear(u32),
    #[error("no room {0}")]
    RoomNotFound(RoomId),
    #[error("search failed")]
    SearchFailed(#[source] QueryError),
    #[error("failed to lay out the timetable")]
    TimetableFailed(#[from] AllocationError),
    #[error("failed to build the sitemap")]
    Sitemap(#[from] SitemapError),
    #[error("failed to render the page")]
    Render(#[from] askama::Error),
}

impl IntoResponse for RouteError {
    fn into_response(self) -> Response {
        let status = match &self {
            RouteError::HostNotAllowed(_) => StatusCode::BAD_REQUEST,
            RouteError::EventNotFound(_)
            | RouteError::NoEventsInYear(_)
            | RouteError::RoomNotFound(_) => StatusCode::NOT_FOUND,
            RouteError::EventLookupFailed(_)
            | RouteError::RelatedEventsFailed(_)
            | RouteError::EventsLoadFailed(_)
            | RouteError::SearchFailed(_)
            | RouteError::TimetableFailed(_)
            | RouteError::Sitemap(_)
            | RouteError::Render(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if status.is_server_error() {
            tracing::error!("{status}: {self:?}");
        } else {
            tracing::warn!("{status}: {self:?}");
        }
        (status, self.to_string()).into_response()
    }
}
