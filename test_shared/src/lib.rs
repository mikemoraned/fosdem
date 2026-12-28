#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test reports failure by panicking"
)]

use chrono::{Datelike, NaiveDate, NaiveTime};
use const_format::formatcp;
use shared::model::{Event, EventId, Person, PersonId, RoomId};
use url::Url;

// common theme here is a search on "gnome" which should find these related events in the different years

pub const SEARCH_TERM: &str = "gnome";

pub const EVENT_ID_2025: EventId = EventId::new(2025, 5649);
pub const EVENT_ID_2025_BACKWARDS_COMPATIBLE_PATH: &str =
    formatcp!("/event/{}/", EVENT_ID_2025.event_in_year());
pub const EVENT_ID_2025_CANONICAL_PATH: &str = formatcp!(
    "/{}/event/{}/",
    EVENT_ID_2025.year(),
    EVENT_ID_2025.event_in_year()
);
pub const EVENT_ID_2025_CONTENT_SAMPLE: &str =
    "The GNOME project has some end-to-end tests running with openQA and os-autoinst";

pub const EVENT_ID_2026: EventId = EventId::new(2026, 8816);
pub const EVENT_ID_2026_CANONICAL_PATH: &str = formatcp!(
    "/{}/event/{}/",
    EVENT_ID_2026.year(),
    EVENT_ID_2026.event_in_year()
);
pub const EVENT_ID_2026_CONTENT_SAMPLE: &str =
    "In this talk, I'm going to present recent efforts to run GNOME OS on phones";

pub fn event_id_as_anchor_text(event_id: EventId) -> String {
    format!(
        "<a name=\"{}-{}\"></a>",
        event_id.year(),
        event_id.event_in_year()
    )
}

pub fn make_event(id: u32, date: NaiveDate, start: NaiveTime, duration: u32, room: &str) -> Event {
    let year = u32::try_from(date.year()).unwrap();
    Event {
        id: EventId::new(year, id),
        guid: format!("guid-{id}"),
        year,
        date,
        start,
        duration,
        room: RoomId::new(room.to_string()),
        track: "Test Track".to_string(),
        title: format!("Event {id}"),
        slug: format!("event-{id}"),
        url: Url::parse("https://example.com").unwrap(),
        r#abstract: String::new(),
        slides: vec![],
        presenters: vec![Person {
            id: PersonId::new(year, 1),
            name: "Test".to_string(),
        }],
        links: vec![],
    }
}
