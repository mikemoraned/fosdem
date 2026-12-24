use std::collections::{HashMap, HashSet};

use chrono::{Duration, NaiveDate, NaiveTime};
use shared::model::Event;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AllocationError {
    #[error("no slot duration fits the events on {0}")]
    NoValidSlotDuration(NaiveDate),
}

enum AllocationResult {
    Satisfied(Timetable),
    Unsatisfied,
}

// A Timetable is an allocation of Events into TimeSlots for a single day.
// invariants:
// * A Timetable never spans multiple days
// * `slots` is an ordered series of TimeSlots separated by `slot_duration`. In other words `slots` has no gaps
#[derive(Debug)]
pub struct Timetable {
    pub day: NaiveDate,
    pub slots: Vec<TimeSlot>,
    pub slot_duration: Duration,
}

impl Timetable {
    pub fn unique_events(&self) -> Vec<&Event> {
        let mut seen = HashSet::new();
        self.slots
            .iter()
            .flat_map(|slot| slot.overlaps.values())
            .map(|overlap| overlap.event())
            .filter(|event| seen.insert(event.id))
            .collect()
    }

    pub fn unique_streams(&self) -> Vec<Stream> {
        let mut streams: Vec<_> = self
            .slots
            .iter()
            .flat_map(|slot| slot.overlaps.keys())
            .cloned()
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();
        streams.sort();
        streams
    }
}

// A TimeSlot has a start and can overlap with different Events in different Streams
// invariants:
// * The same Event event may appear in an EventOverlap in multiple Streams
// * The same Event cannot have multiple occurrences via different EventOverlaps in the same Stream
#[derive(Debug)]
pub struct TimeSlot {
    pub start: NaiveTime,
    pub overlaps: HashMap<Stream, EventOverlap>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stream {
    Room(String),
}

// an Event overlaps with a Slot via it's Beginning, Middle, or End
// invariants:
// * An Event has one Beginning and one End overlap, with different Slots
// * An Event may have zero to many Middle overlaps
#[derive(Debug)]
pub enum EventOverlap {
    Beginning {
        event: Box<Event>,
        slot_coverage: usize,
    },
    Middle(Box<Event>),
    End(Box<Event>),
}

impl EventOverlap {
    pub fn event(&self) -> &Event {
        match self {
            EventOverlap::Beginning { event, .. }
            | EventOverlap::Middle(event)
            | EventOverlap::End(event) => event,
        }
    }
}

// takes multiple events and allocates them to Slots in a Timetable
// automatically determines the maximum slot_duration that satisfies invariants
// invariants:
// * Timetables are returned in sorted order, ordered by `day`
// * each Event may only appear in a single Timetable
pub fn allocate(events: &[Event]) -> Result<Vec<Timetable>, AllocationError> {
    let slot_durations = [
        Duration::minutes(15),
        Duration::minutes(10),
        Duration::minutes(5),
        Duration::minutes(1),
    ];

    // Group events by day
    let mut events_by_day: HashMap<NaiveDate, Vec<&Event>> = HashMap::new();
    for event in events {
        events_by_day.entry(event.date).or_default().push(event);
    }

    // Create a Timetable for each day, finding the maximum slot duration that works
    let mut timetables: Vec<Timetable> = Vec::new();

    for (day, day_events) in events_by_day {
        let mut found = false;
        for &duration in &slot_durations {
            match create_timetable_for_day(day, &day_events, duration) {
                AllocationResult::Satisfied(timetable) => {
                    timetables.push(timetable);
                    found = true;
                    break;
                }
                AllocationResult::Unsatisfied => continue,
            }
        }
        if !found {
            return Err(AllocationError::NoValidSlotDuration(day));
        }
    }

    // Sort by day
    timetables.sort_by_key(|t| t.day);

    Ok(timetables)
}

fn create_timetable_for_day(
    day: NaiveDate,
    events: &[&Event],
    slot_duration: Duration,
) -> AllocationResult {
    if events.is_empty() {
        return AllocationResult::Satisfied(Timetable {
            day,
            slots: vec![],
            slot_duration,
        });
    }

    // Find the earliest start and latest end times for this day
    let earliest_start = events
        .iter()
        .map(|e| e.starting_time().time())
        .min()
        .unwrap();
    let latest_end = events.iter().map(|e| e.ending_time().time()).max().unwrap();

    // Create contiguous slots from earliest to latest
    let mut slots: Vec<TimeSlot> = vec![];
    let mut current_time = earliest_start;
    while current_time < latest_end {
        slots.push(TimeSlot {
            start: current_time,
            overlaps: HashMap::new(),
        });
        current_time += slot_duration;
    }

    // Allocate each event to its overlapping slots
    for event in events {
        let event_start = event.starting_time().time();
        let event_end = event.ending_time().time();
        let stream = Stream::Room(event.room.clone());

        // Find slots this event overlaps with
        let overlapping_slots: Vec<usize> = slots
            .iter()
            .enumerate()
            .filter(|(_, slot)| {
                let slot_start = slot.start;
                let slot_end = slot.start + slot_duration;
                // Event overlaps with slot if they intersect
                event_start < slot_end && event_end > slot_start
            })
            .map(|(idx, _)| idx)
            .collect();

        if overlapping_slots.is_empty() {
            continue;
        }

        let first_slot = *overlapping_slots.first().unwrap();
        let last_slot = *overlapping_slots.last().unwrap();

        for slot_idx in overlapping_slots {
            // Check invariant: same Event cannot have multiple occurrences in same Stream
            if slots[slot_idx].overlaps.contains_key(&stream) {
                return AllocationResult::Unsatisfied;
            }

            let slot_coverage = last_slot - first_slot + 1;
            let overlap = if slot_idx == first_slot {
                EventOverlap::Beginning {
                    event: Box::new((*event).clone()),
                    slot_coverage,
                }
            } else if slot_idx == last_slot {
                EventOverlap::End(Box::new((*event).clone()))
            } else {
                EventOverlap::Middle(Box::new((*event).clone()))
            };

            slots[slot_idx].overlaps.insert(stream.clone(), overlap);
        }
    }

    AllocationResult::Satisfied(Timetable {
        day,
        slots,
        slot_duration,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;
    use shared::model::{EventId, Person, PersonId};
    use url::Url;

    fn make_event(id: u32, date: NaiveDate, start: NaiveTime, duration: u32, room: &str) -> Event {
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

    // Assertion helpers for invariants

    fn assert_timetable_never_spans_multiple_days(timetable: &Timetable) {
        for event in timetable.unique_events() {
            assert_eq!(event.date, timetable.day);
        }
    }

    fn assert_slots_have_no_gaps(timetable: &Timetable) {
        for i in 1..timetable.slots.len() {
            let prev_start = timetable.slots[i - 1].start;
            let curr_start = timetable.slots[i].start;
            let expected = prev_start + timetable.slot_duration;
            assert_eq!(
                curr_start, expected,
                "Slots must be consecutive with no gaps"
            );
        }
    }

    fn assert_event_has_one_beginning_and_one_end_in_different_slots(timetable: &Timetable) {
        let mut beginnings: HashMap<EventId, Vec<usize>> = HashMap::new();
        let mut ends: HashMap<EventId, Vec<usize>> = HashMap::new();

        for (slot_idx, slot) in timetable.slots.iter().enumerate() {
            for overlap in slot.overlaps.values() {
                match overlap {
                    EventOverlap::Beginning { .. } => {
                        beginnings
                            .entry(overlap.event().id)
                            .or_default()
                            .push(slot_idx);
                    }
                    EventOverlap::End(_) => {
                        ends.entry(overlap.event().id).or_default().push(slot_idx);
                    }
                    EventOverlap::Middle(_) => {}
                }
            }
        }

        for event in timetable.unique_events() {
            let begin_slots = beginnings
                .get(&event.id)
                .expect("Event should have Beginning");
            let end_slots = ends.get(&event.id).expect("Event should have End");

            assert_eq!(
                begin_slots.len(),
                1,
                "Event should have exactly one Beginning"
            );
            assert_eq!(end_slots.len(), 1, "Event should have exactly one End");
            assert_ne!(
                begin_slots[0], end_slots[0],
                "Beginning and End should be in different slots"
            );
        }
    }

    fn assert_timetables_sorted_by_day(timetables: &[Timetable]) {
        for i in 1..timetables.len() {
            assert!(
                timetables[i - 1].day <= timetables[i].day,
                "Timetables should be sorted by day"
            );
        }
    }

    fn assert_event_appears_in_single_timetable(timetables: &[Timetable]) {
        let mut event_to_timetables: HashMap<EventId, Vec<usize>> = HashMap::new();
        for (tt_idx, timetable) in timetables.iter().enumerate() {
            for event in timetable.unique_events() {
                event_to_timetables
                    .entry(event.id)
                    .or_default()
                    .push(tt_idx);
            }
        }

        let events_in_multiple: Vec<_> = event_to_timetables
            .iter()
            .filter(|(_, tts)| tts.len() > 1)
            .collect();

        assert!(
            events_in_multiple.is_empty(),
            "Events appearing in multiple timetables: {:?}",
            events_in_multiple
        );
    }

    // Tests

    #[test]
    fn test_timetable_single_day() {
        let day1 = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let day2 = NaiveDate::from_ymd_opt(2024, 2, 4).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = vec![
            make_event(1, day1, start, 30, "Room1"),
            make_event(2, day2, start, 30, "Room1"),
        ];

        let timetables = allocate(&events).unwrap();

        for timetable in &timetables {
            assert_timetable_never_spans_multiple_days(timetable);
        }
    }

    #[test]
    fn test_timetable_slots_no_gaps() {
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = vec![make_event(1, day, start, 60, "Room1")];

        let timetables = allocate(&events).unwrap();

        for timetable in &timetables {
            assert_slots_have_no_gaps(timetable);
        }
    }

    #[test]
    fn test_event_has_one_beginning_and_one_end_in_different_slots() {
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = vec![make_event(1, day, start, 60, "Room1")];

        let timetables = allocate(&events).unwrap();

        for timetable in &timetables {
            assert_event_has_one_beginning_and_one_end_in_different_slots(timetable);
        }
    }

    #[test]
    fn test_timetables_sorted_by_day() {
        let day1 = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let day2 = NaiveDate::from_ymd_opt(2024, 2, 4).unwrap();
        let day3 = NaiveDate::from_ymd_opt(2024, 2, 5).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = vec![
            make_event(2, day2, start, 30, "Room1"),
            make_event(3, day3, start, 30, "Room1"),
            make_event(1, day1, start, 30, "Room1"),
        ];

        let timetables = allocate(&events).unwrap();

        assert_timetables_sorted_by_day(&timetables);
    }

    #[test]
    fn test_event_appears_in_single_timetable() {
        let day1 = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let day2 = NaiveDate::from_ymd_opt(2024, 2, 4).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = vec![
            make_event(1, day1, start, 30, "Room1"),
            make_event(2, day2, start, 30, "Room1"),
        ];

        let timetables = allocate(&events).unwrap();

        assert_event_appears_in_single_timetable(&timetables);
    }

    // slot_coverage tests

    fn get_slot_coverage_for_event(timetable: &Timetable, event_id: EventId) -> Option<usize> {
        for slot in &timetable.slots {
            for overlap in slot.overlaps.values() {
                if let EventOverlap::Beginning { slot_coverage, .. } = overlap
                    && overlap.event().id == event_id
                {
                    return Some(*slot_coverage);
                }
            }
        }
        None
    }

    #[test]
    fn test_slot_coverage_15min_event_with_5min_slots() {
        // 15 minute event with 5 minute slots = 3 slots
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = [make_event(1, day, start, 15, "Room1")];
        let event_refs: Vec<&Event> = events.iter().collect();

        let result = create_timetable_for_day(day, &event_refs, Duration::minutes(5));
        let AllocationResult::Satisfied(timetable) = result else {
            panic!("Expected Satisfied result");
        };

        let coverage = get_slot_coverage_for_event(&timetable, events[0].id);
        assert_eq!(
            coverage,
            Some(3),
            "15min event with 5min slots should cover 3 slots"
        );
    }

    #[test]
    fn test_slot_coverage_30min_event_with_15min_slots() {
        // 30 minute event with 15 minute slots = 2 slots
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = [make_event(1, day, start, 30, "Room1")];
        let event_refs: Vec<&Event> = events.iter().collect();

        let result = create_timetable_for_day(day, &event_refs, Duration::minutes(15));
        let AllocationResult::Satisfied(timetable) = result else {
            panic!("Expected Satisfied result");
        };

        let coverage = get_slot_coverage_for_event(&timetable, events[0].id);
        assert_eq!(
            coverage,
            Some(2),
            "30min event with 15min slots should cover 2 slots"
        );
    }

    #[test]
    fn test_slot_coverage_60min_event_with_15min_slots() {
        // 60 minute event with 15 minute slots = 4 slots
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();

        let events = [make_event(1, day, start, 60, "Room1")];
        let event_refs: Vec<&Event> = events.iter().collect();

        let result = create_timetable_for_day(day, &event_refs, Duration::minutes(15));
        let AllocationResult::Satisfied(timetable) = result else {
            panic!("Expected Satisfied result");
        };

        let coverage = get_slot_coverage_for_event(&timetable, events[0].id);
        assert_eq!(
            coverage,
            Some(4),
            "60min event with 15min slots should cover 4 slots"
        );
    }
}
