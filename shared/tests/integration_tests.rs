#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test reports failure by panicking"
)]

use std::fs;
use std::path::Path;

use shared::{
    inmemory_openai::InMemoryOpenAIQueryable,
    model::{Event, EventId},
    query_embedder::OpenAIQueryEmbedder,
    queryable::{Queryable, YearFilter},
};
use test_shared::{EVENT_ID_2025, EVENT_ID_2026};

const STATE_OF_GO_2024: EventId = EventId::new(2024, 1681);
const STATE_OF_GO_2027: EventId = EventId::new(2027, 13462);
const EVERY_EVENT: u8 = u8::MAX;

async fn queryable() -> InMemoryOpenAIQueryable {
    InMemoryOpenAIQueryable::connect(
        Path::new("./data/model"),
        Box::new(OpenAIQueryEmbedder::new("dummy")),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn test_can_find_expected_content() {
    let queryable = queryable().await;

    let expected_event_ids_found = vec![EVENT_ID_2025, EVENT_ID_2026];
    let mut actual_event_ids_found = vec![];
    for event_id in expected_event_ids_found.iter() {
        if queryable
            .find_event_by_id(*event_id)
            .await
            .unwrap()
            .is_some()
        {
            actual_event_ids_found.push(*event_id);
        }
    }

    assert_eq!(expected_event_ids_found, actual_event_ids_found);
}

#[tokio::test]
async fn test_events_sharing_a_title_have_their_own_embeddings() {
    let related = queryable()
        .await
        .find_related_events(STATE_OF_GO_2027, EVERY_EVENT, YearFilter::Only(2024))
        .await
        .unwrap();

    let state_of_go_2024 = related
        .iter()
        .find(|item| item.event.id == STATE_OF_GO_2024)
        .unwrap();
    assert!(state_of_go_2024.distance > 0.0);
}

#[test]
fn test_events_round_trip_unchanged() {
    let json = fs::read_to_string("./data/model/events.json").unwrap();
    let original: serde_json::Value = serde_json::from_str(&json).unwrap();

    let events: Vec<Event> = serde_json::from_value(original.clone()).unwrap();

    assert_eq!(serde_json::to_value(events).unwrap(), original);
}
