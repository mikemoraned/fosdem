use std::collections::HashMap;

use chrono::{Duration, NaiveDate, NaiveTime};
use shared::model::{Event, EventId};
use thiserror::Error;

use crate::timetable::{EventOverlap, Stream, TimeSlot, Timetable};

#[derive(Debug, Error)]
pub enum AllocationError {
    #[error("no slot duration fits the events on {0}")]
    NoValidSlotDuration(NaiveDate),
    #[error("event {0} fills no slot")]
    EventFillsNoSlot(EventId),
}

enum AllocationResult {
    Satisfied(Timetable),
    Unsatisfied,
}

const SLOT_DURATIONS_LONGEST_FIRST: [Duration; 4] = [
    Duration::minutes(15),
    Duration::minutes(10),
    Duration::minutes(5),
    Duration::minutes(1),
];

/// Lays out the events in one timetable for each day, sorted by day.
///
/// Each timetable holds the events of its day, in the longest slot duration in which no two
/// events of one room share a slot. Returns an error naming a day that no slot duration fits,
/// or an event that fills no slot, such as one that crosses midnight.
pub fn allocate(events: &[Event]) -> Result<Vec<Timetable>, AllocationError> {
    let mut events_by_day: HashMap<NaiveDate, Vec<&Event>> = HashMap::new();
    for event in events {
        events_by_day.entry(event.date).or_default().push(event);
    }

    let mut timetables = events_by_day
        .into_iter()
        .map(|(day, day_events)| timetable_for_day(day, &day_events))
        .collect::<Result<Vec<_>, _>>()?;
    timetables.sort_by_key(|t| t.day);

    Ok(timetables)
}

fn timetable_for_day(day: NaiveDate, events: &[&Event]) -> Result<Timetable, AllocationError> {
    for &slot_duration in &SLOT_DURATIONS_LONGEST_FIRST {
        if let AllocationResult::Satisfied(timetable) =
            create_timetable_for_day(day, events, slot_duration)?
        {
            return Ok(timetable);
        }
    }
    Err(AllocationError::NoValidSlotDuration(day))
}

fn create_timetable_for_day(
    day: NaiveDate,
    events: &[&Event],
    slot_duration: Duration,
) -> Result<AllocationResult, AllocationError> {
    let (Some(earliest_start), Some(latest_end)) = (
        events.iter().map(|e| e.starting_time().time()).min(),
        events.iter().map(|e| e.ending_time().time()).max(),
    ) else {
        return Ok(AllocationResult::Satisfied(Timetable {
            day,
            slots: vec![],
            slot_duration,
        }));
    };

    let mut slots = empty_slots(earliest_start, latest_end, slot_duration);

    for event in events {
        let stream = Stream::Room(event.room.clone());
        let overlapping_slots = slots_overlapping(&slots, event, slot_duration);

        for (slot_idx, overlap) in overlaps_in_slots(event, &overlapping_slots)? {
            let stream_already_filled = slots[slot_idx].overlaps.contains_key(&stream);
            if stream_already_filled {
                return Ok(AllocationResult::Unsatisfied);
            }
            slots[slot_idx].overlaps.insert(stream.clone(), overlap);
        }
    }

    Ok(AllocationResult::Satisfied(Timetable {
        day,
        slots,
        slot_duration,
    }))
}

fn empty_slots(start: NaiveTime, end: NaiveTime, slot_duration: Duration) -> Vec<TimeSlot> {
    let mut slots = vec![];
    let mut current_time = start;
    while current_time < end {
        slots.push(TimeSlot {
            start: current_time,
            overlaps: HashMap::new(),
        });
        current_time += slot_duration;
    }
    slots
}

fn overlaps_in_slots(
    event: &Event,
    slot_indices: &[usize],
) -> Result<Vec<(usize, EventOverlap)>, AllocationError> {
    let (Some(&first_slot), Some(&last_slot)) = (slot_indices.first(), slot_indices.last()) else {
        return Err(AllocationError::EventFillsNoSlot(event.id));
    };
    let slot_coverage = last_slot - first_slot + 1;
    let overlaps = slot_indices
        .iter()
        .map(|&slot_idx| {
            let overlap = if slot_idx == first_slot {
                EventOverlap::Beginning {
                    event: Box::new(event.clone()),
                    slot_coverage,
                }
            } else if slot_idx == last_slot {
                EventOverlap::End(Box::new(event.clone()))
            } else {
                EventOverlap::Middle(Box::new(event.clone()))
            };
            (slot_idx, overlap)
        })
        .collect();
    Ok(overlaps)
}

fn slots_overlapping(slots: &[TimeSlot], event: &Event, slot_duration: Duration) -> Vec<usize> {
    let event_start = event.starting_time().time();
    let event_end = event.ending_time().time();
    slots
        .iter()
        .enumerate()
        .filter(|(_, slot)| event_start < slot.start + slot_duration && event_end > slot.start)
        .map(|(idx, _)| idx)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::model::EventId;
    use test_shared::make_event;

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
    fn test_event_that_crosses_midnight_is_refused() {
        const EVENT_MINUTES: u32 = 60;
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(23, 30, 0).unwrap();
        let events = vec![make_event(1, day, start, EVENT_MINUTES, "Room1")];

        let result = allocate(&events);

        assert!(
            matches!(result, Err(AllocationError::EventFillsNoSlot(id)) if id == EventId::new(2024, 1)),
            "result: {result:?}"
        );
    }

    #[test]
    fn test_event_of_no_minutes_on_a_slot_boundary_is_refused() {
        const EVENT_MINUTES: u32 = 0;
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();
        let events = vec![make_event(1, day, start, EVENT_MINUTES, "Room1")];

        let result = allocate(&events);

        assert!(
            matches!(result, Err(AllocationError::EventFillsNoSlot(id)) if id == EventId::new(2024, 1)),
            "result: {result:?}"
        );
    }

    fn slot_coverage_of_one_event(event_minutes: u32, slot_minutes: i64) -> Option<usize> {
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();
        let events = [make_event(1, day, start, event_minutes, "Room1")];
        let event_refs: Vec<&Event> = events.iter().collect();

        let result =
            create_timetable_for_day(day, &event_refs, Duration::minutes(slot_minutes)).unwrap();
        let AllocationResult::Satisfied(timetable) = result else {
            panic!("Expected Satisfied result");
        };

        get_slot_coverage_for_event(&timetable, events[0].id)
    }

    #[test]
    fn test_slot_coverage_15min_event_with_5min_slots() {
        const EVENT_MINUTES: u32 = 15;
        const SLOT_MINUTES: i64 = 5;
        const SLOTS_FILLED: usize = 3;

        assert_eq!(
            slot_coverage_of_one_event(EVENT_MINUTES, SLOT_MINUTES),
            Some(SLOTS_FILLED)
        );
    }

    #[test]
    fn test_slot_coverage_30min_event_with_15min_slots() {
        const EVENT_MINUTES: u32 = 30;
        const SLOT_MINUTES: i64 = 15;
        const SLOTS_FILLED: usize = 2;

        assert_eq!(
            slot_coverage_of_one_event(EVENT_MINUTES, SLOT_MINUTES),
            Some(SLOTS_FILLED)
        );
    }

    #[test]
    fn test_slot_coverage_60min_event_with_15min_slots() {
        const EVENT_MINUTES: u32 = 60;
        const SLOT_MINUTES: i64 = 15;
        const SLOTS_FILLED: usize = 4;

        assert_eq!(
            slot_coverage_of_one_event(EVENT_MINUTES, SLOT_MINUTES),
            Some(SLOTS_FILLED)
        );
    }
}
