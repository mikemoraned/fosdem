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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RelatedEvents {
    Include,
    Exclude,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum YearFilter {
    All,
    Only(u32),
}

impl YearFilter {
    pub fn includes(self, year: u32) -> bool {
        match self {
            YearFilter::All => true,
            YearFilter::Only(only) => only == year,
        }
    }
}

impl From<Option<u32>> for YearFilter {
    fn from(year: Option<u32>) -> YearFilter {
        match year {
            Some(year) => YearFilter::Only(year),
            None => YearFilter::All,
        }
    }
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
        year_filter: YearFilter,
    ) -> Result<Vec<SearchItem>, QueryError>;

    async fn search(
        &self,
        query: &str,
        limit: u8,
        related_events: RelatedEvents,
        year_filter: YearFilter,
    ) -> Result<Vec<SearchItem>, QueryError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_years_includes_any_year() {
        assert!(YearFilter::All.includes(2024));
        assert!(YearFilter::All.includes(2027));
    }

    #[test]
    fn test_only_a_year_includes_that_year_alone() {
        assert!(YearFilter::Only(2025).includes(2025));
        assert!(!YearFilter::Only(2025).includes(2026));
    }

    #[test]
    fn test_no_year_means_all_years() {
        assert_eq!(YearFilter::from(None), YearFilter::All);
        assert_eq!(YearFilter::from(Some(2025)), YearFilter::Only(2025));
    }
}
