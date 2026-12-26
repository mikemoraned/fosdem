#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test reports failure by panicking"
)]

use std::collections::HashMap;

use chrono::{Duration, NaiveDate, NaiveTime};
use planning::allocation::allocate;
use planning::timetable::{EventOverlap, Stream, Timetable};
use proptest::prelude::*;
use shared::model::{Event, EventId};
use test_shared::make_event;

const FIRST_DAY: (i32, u32, u32) = (2024, 2, 3);
const DAYS: u64 = 3;
const ROOMS: usize = 4;
const DAY_STARTS_AT: (u32, u32) = (9, 0);
const MAX_EVENTS_IN_A_ROOM: usize = 6;

/// An event that follows the previous event in its room after `gap` minutes.
#[derive(Debug, Clone)]
struct Booking {
    gap: u32,
    duration: u32,
}

/// The events of one day in one room, back to back with gaps, so none overlap.
#[derive(Debug, Clone)]
struct RoomDay {
    day_offset: u64,
    room_index: usize,
    bookings: Vec<Booking>,
}

fn booking() -> impl Strategy<Value = Booking> {
    (0u32..30, 1u32..90).prop_map(|(gap, duration)| Booking { gap, duration })
}

fn room_days() -> impl Strategy<Value = Vec<RoomDay>> {
    let room_day = (
        0..DAYS,
        0..ROOMS,
        prop::collection::vec(booking(), 0..MAX_EVENTS_IN_A_ROOM),
    );
    prop::collection::vec(room_day, 1..8).prop_map(|entries| {
        entries
            .into_iter()
            .map(|(day_offset, room_index, bookings)| ((day_offset, room_index), bookings))
            .collect::<HashMap<_, _>>()
            .into_iter()
            .map(|((day_offset, room_index), bookings)| RoomDay {
                day_offset,
                room_index,
                bookings,
            })
            .collect()
    })
}

fn events_from(room_days: &[RoomDay]) -> Vec<Event> {
    let (y, m, d) = FIRST_DAY;
    let first_day = NaiveDate::from_ymd_opt(y, m, d).unwrap();
    let (h, min) = DAY_STARTS_AT;
    let day_start = NaiveTime::from_hms_opt(h, min, 0).unwrap();
    let mut events = vec![];
    for room_day in room_days {
        let date = first_day + chrono::Days::new(room_day.day_offset);
        let room = format!("Room{}", room_day.room_index);
        let mut start = day_start;
        for booking in &room_day.bookings {
            start += Duration::minutes(booking.gap.into());
            let id = u32::try_from(events.len()).unwrap();
            events.push(make_event(id, date, start, booking.duration, &room));
            start += Duration::minutes(booking.duration.into());
        }
    }
    events
}

/// The slots, by index, in which each event's stream holds that event.
fn slots_by_event(
    timetable: &Timetable,
) -> HashMap<(EventId, Stream), Vec<(usize, &EventOverlap)>> {
    let mut by_event: HashMap<_, Vec<_>> = HashMap::new();
    for (idx, slot) in timetable.slots.iter().enumerate() {
        for (stream, overlap) in &slot.overlaps {
            by_event
                .entry((overlap.event().id, stream.clone()))
                .or_default()
                .push((idx, overlap));
        }
    }
    by_event
}

proptest! {
    #[test]
    fn timetables_are_sorted_by_day_with_one_per_day(room_days in room_days()) {
        let timetables = allocate(&events_from(&room_days)).unwrap();

        let days: Vec<NaiveDate> = timetables.iter().map(|t| t.day).collect();
        prop_assert!(days.windows(2).all(|pair| pair[0] < pair[1]), "days: {:?}", days);
    }

    #[test]
    fn a_timetable_holds_only_events_of_its_day(room_days in room_days()) {
        let timetables = allocate(&events_from(&room_days)).unwrap();

        for timetable in &timetables {
            for event in timetable.unique_events() {
                prop_assert_eq!(event.date, timetable.day);
            }
        }
    }

    #[test]
    fn slots_are_separated_by_the_slot_duration(room_days in room_days()) {
        let timetables = allocate(&events_from(&room_days)).unwrap();

        for timetable in &timetables {
            for pair in timetable.slots.windows(2) {
                prop_assert_eq!(pair[1].start, pair[0].start + timetable.slot_duration);
            }
        }
    }

    #[test]
    fn every_event_appears_in_exactly_one_timetable(room_days in room_days()) {
        let events = events_from(&room_days);
        let timetables = allocate(&events).unwrap();

        let mut appearances: HashMap<EventId, usize> = HashMap::new();
        for timetable in &timetables {
            for event in timetable.unique_events() {
                *appearances.entry(event.id).or_default() += 1;
            }
        }
        for event in &events {
            prop_assert_eq!(appearances.get(&event.id), Some(&1), "event: {:?}", event.id);
        }
    }

    #[test]
    fn an_event_begins_once_and_ends_in_a_later_slot_when_it_fills_several(
        room_days in room_days()
    ) {
        let timetables = allocate(&events_from(&room_days)).unwrap();

        for timetable in &timetables {
            for (key, slots) in slots_by_event(timetable) {
                let beginnings: Vec<usize> = slots
                    .iter()
                    .filter(|(_, o)| matches!(o, EventOverlap::Beginning { .. }))
                    .map(|(idx, _)| *idx)
                    .collect();
                let ends: Vec<usize> = slots
                    .iter()
                    .filter(|(_, o)| matches!(o, EventOverlap::End(_)))
                    .map(|(idx, _)| *idx)
                    .collect();
                prop_assert_eq!(beginnings.len(), 1, "event: {:?}", key);
                if slots.len() == 1 {
                    prop_assert!(ends.is_empty(), "event: {:?}", key);
                } else {
                    prop_assert_eq!(ends.len(), 1, "event: {:?}", key);
                    prop_assert!(beginnings[0] < ends[0], "event: {:?}", key);
                }
            }
        }
    }

    #[test]
    fn slot_coverage_counts_the_slots_an_event_fills(room_days in room_days()) {
        let timetables = allocate(&events_from(&room_days)).unwrap();

        for timetable in &timetables {
            for (key, slots) in slots_by_event(timetable) {
                let slot_coverage = slots.iter().find_map(|(_, o)| match o {
                    EventOverlap::Beginning { slot_coverage, .. } => Some(*slot_coverage),
                    _ => None,
                });
                prop_assert_eq!(slot_coverage, Some(slots.len()), "event: {:?}", key);
            }
        }
    }
}
