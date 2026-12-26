use chrono::NaiveDate;
use shared::model::{Event, RoomId, SearchItem};
use std::collections::BTreeMap;
use unicode_segmentation::UnicodeSegmentation;
use url::Url;

#[derive(Debug, Clone, PartialEq)]
pub struct ItemsInYear {
    pub year: u32,
    pub items: Vec<SearchItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EventsOnDay {
    pub day: NaiveDate,
    pub anchor: String,
    pub short_name: String,
    pub events: Vec<Event>,
}

fn count_graphemes(s: &str) -> usize {
    UnicodeSegmentation::graphemes(s, true).count()
}

#[askama::filter_fn]
pub fn truncate_title(
    title: &str,
    _: &dyn askama::Values,
    max_size: usize,
) -> ::askama::Result<String> {
    if count_graphemes(title) <= max_size {
        return Ok(title.to_string());
    }

    let suffix = " …";
    let suffix_length = count_graphemes(suffix);
    let mut available = max_size - suffix_length;

    let chunks = title.split_word_bounds().collect::<Vec<&str>>();
    let mut limited = vec![];
    for chunk in chunks {
        let chunk_length = count_graphemes(chunk);
        if available >= chunk_length {
            limited.push(chunk);
            available -= chunk_length;
        } else {
            break;
        }
    }
    limited.push(suffix);
    Ok(limited.join(""))
}

#[askama::filter_fn]
pub fn distance_similarity(distance: &f64, _: &dyn askama::Values) -> ::askama::Result<String> {
    let similarity = 1.0 - distance;
    Ok(format!("{:.2}", similarity))
}

#[askama::filter_fn]
pub fn distance_icon(distance: &f64, _: &dyn askama::Values) -> ::askama::Result<String> {
    let similarity = 1.0 - distance;
    let assumed_max_typical_similarity = 0.60;
    let opacity = (similarity / assumed_max_typical_similarity).min(1.0f64);
    Ok(format!(
        "<i class=\"fa-solid fa-circle\" style=\"opacity: {}\"></i>",
        opacity
    ))
}

#[askama::filter_fn]
pub fn order_event_by_time_then_place(
    events: &[Event],
    _: &dyn askama::Values,
) -> ::askama::Result<Vec<Event>> {
    let mut ordered = Vec::from(events);
    ordered.sort_by(|a, b| {
        if a.starting_time() == b.starting_time() {
            a.room.cmp(&b.room)
        } else {
            a.starting_time().cmp(&b.starting_time())
        }
    });
    Ok(ordered)
}

#[askama::filter_fn]
pub fn group_items_by_year(
    items: &[SearchItem],
    _: &dyn askama::Values,
) -> ::askama::Result<Vec<ItemsInYear>> {
    let mut grouped: BTreeMap<u32, Vec<SearchItem>> = BTreeMap::new();

    for item in items {
        grouped
            .entry(item.event.year)
            .or_default()
            .push(item.clone());
    }

    // Convert to Vec and sort by year (descending - most recent first)
    let mut result: Vec<ItemsInYear> = grouped
        .into_iter()
        .map(|(year, items)| ItemsInYear { year, items })
        .collect();
    result.sort_by_key(|r| std::cmp::Reverse(r.year));

    Ok(result)
}

#[askama::filter_fn]
pub fn group_events_by_day(
    events: &[Event],
    _: &dyn askama::Values,
) -> ::askama::Result<Vec<EventsOnDay>> {
    let mut grouped: BTreeMap<NaiveDate, Vec<Event>> = BTreeMap::new();

    for event in events {
        grouped.entry(event.date).or_default().push(event.clone());
    }

    let result: Vec<EventsOnDay> = grouped
        .into_iter()
        .map(|(day, events)| {
            let short_name = day.format("%a").to_string();
            EventsOnDay {
                day,
                anchor: short_name.to_lowercase(),
                short_name,
                events,
            }
        })
        .collect();

    Ok(result)
}

fn nav_room(room: &str) -> String {
    let first_word = room
        .split_once(' ')
        .map_or(room, |(first_word, _)| first_word);
    first_word.to_lowercase().replace('.', "")
}

#[askama::filter_fn]
pub fn nav_url(
    event: &Event,
    _: &dyn askama::Values,
    current_event: &Option<Event>,
) -> ::askama::Result<Url> {
    let path = match current_event {
        Some(current_event) => format!(
            "r/{}/{}",
            nav_room(&current_event.room),
            nav_room(&event.room)
        ),
        None => format!("l/{}", nav_room(&event.room)),
    };
    #[expect(
        clippy::unwrap_used,
        reason = "an https URL on a constant host parses whatever its path holds"
    )]
    let url = Url::parse(&format!("https://nav.fosdem.org/{path}")).unwrap();
    Ok(url)
}

#[askama::filter_fn]
pub fn room_nav_url(room: &RoomId, _: &dyn askama::Values) -> ::askama::Result<Url> {
    #[expect(
        clippy::unwrap_used,
        reason = "an https URL on a constant host parses whatever its path holds"
    )]
    let url = Url::parse(&format!(
        "https://nav.fosdem.org/l/{}",
        nav_room(&room.to_string())
    ))
    .unwrap();
    Ok(url)
}

#[askama::filter_fn]
pub fn sojourner_url(event: &Event, _: &dyn askama::Values) -> ::askama::Result<Url> {
    #[expect(
        clippy::unwrap_used,
        reason = "an https URL on a constant host parses whatever its path holds"
    )]
    let url = Url::parse(&format!(
        "https://fosdem.sojourner.rocks/{}/event/{}",
        event.year, event.guid
    ))
    .unwrap();
    Ok(url)
}
