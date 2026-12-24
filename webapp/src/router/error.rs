use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use shared::model::{EventId, RoomId};
use shared::queryable::QueryError;
use thiserror::Error;

use super::base_url::HostNotAllowed;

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
    #[error("no room {0}")]
    RoomNotFound(RoomId),
    #[error("search failed")]
    SearchFailed(#[source] QueryError),
}

impl IntoResponse for RouteError {
    fn into_response(self) -> Response {
        let status = match &self {
            RouteError::HostNotAllowed(_) => StatusCode::BAD_REQUEST,
            RouteError::EventNotFound(_) | RouteError::RoomNotFound(_) => StatusCode::NOT_FOUND,
            RouteError::EventLookupFailed(_)
            | RouteError::RelatedEventsFailed(_)
            | RouteError::SearchFailed(_) => StatusCode::INTERNAL_SERVER_ERROR,
        };
        if status.is_server_error() {
            tracing::error!("{status}: {self:?}");
        } else {
            tracing::warn!("{status}: {self:?}");
        }
        (status, self.to_string()).into_response()
    }
}
