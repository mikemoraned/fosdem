use thiserror::Error;

use crate::model::{Event, EventId, SearchItem};
use crate::query_embedder::EmbedError;

pub const MAX_RELATED_EVENTS: u8 = 5;

#[derive(Debug, Error)]
pub enum QueryError {
    #[error("no event titled '{0}'")]
    NoEventTitled(String),
    #[error("failed to embed the query")]
    Embed(#[from] EmbedError),
}

#[expect(
    async_fn_in_trait,
    reason = "every caller uses a concrete implementation, whose futures the compiler checks for Send"
)]
pub trait Queryable {
    async fn load_all_events(&self) -> Result<Vec<Event>, QueryError>;

    async fn find_event_by_id(&self, event_id: EventId) -> Result<Option<Event>, QueryError>;

    async fn find_related_events(
        &self,
        title: &str,
        limit: u8,
        year_filter: Option<u32>,
    ) -> Result<Vec<SearchItem>, QueryError>;

    async fn search(
        &self,
        query: &str,
        limit: u8,
        find_related: bool,
        year_filter: Option<u32>,
    ) -> Result<Vec<SearchItem>, QueryError>;
}
