use chrono::{Datelike, NaiveDate, NaiveTime};
use shared::model::{Event, EventId, Person, PersonId};
use url::Url;

pub fn make_event(id: u32, date: NaiveDate, start: NaiveTime, duration: u32, room: &str) -> Event {
    let year = date.year() as u32;
    Event {
        id: EventId::new(year, id),
        guid: format!("guid-{}", id),
        year,
        date,
        start,
        duration,
        room: room.to_string(),
        track: "Test Track".to_string(),
        title: format!("Event {}", id),
        slug: format!("event-{}", id),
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
