use std::collections::{HashMap, HashSet};

use chrono::{Duration, NaiveDate, NaiveTime};
use shared::model::{Event, RoomId};

/// The events of one day, laid out in slots.
///
/// Every event is on `day`. The slots run in order, each `slot_duration` after the one before.
#[derive(Debug, Clone, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeSlot {
    pub start: NaiveTime,
    pub overlaps: HashMap<Stream, EventOverlap>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Stream {
    Room(RoomId),
}

/// How an event fills one slot of its stream.
///
/// An event has one `Beginning`, in its first slot, whose `slot_coverage` counts the slots the
/// event fills. An event that fills more than one slot has one `End`, in its last slot, and a
/// `Middle` in each slot between.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use shared::model::EventId;
    use test_shared::make_event;

    fn timetable_with(overlaps_by_slot: Vec<Vec<(Stream, EventOverlap)>>) -> Timetable {
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let slots = overlaps_by_slot
            .into_iter()
            .enumerate()
            .map(|(idx, overlaps)| TimeSlot {
                start: NaiveTime::from_hms_opt(10, idx as u32 * 15, 0).unwrap(),
                overlaps: overlaps.into_iter().collect(),
            })
            .collect();
        Timetable {
            day,
            slots,
            slot_duration: Duration::minutes(15),
        }
    }

    fn event(id: u32, room: &str) -> Box<Event> {
        let day = NaiveDate::from_ymd_opt(2024, 2, 3).unwrap();
        let start = NaiveTime::from_hms_opt(10, 0, 0).unwrap();
        Box::new(make_event(id, day, start, 30, room))
    }

    fn room(name: &str) -> Stream {
        Stream::Room(RoomId::new(name.to_string()))
    }

    #[test]
    fn test_unique_events_lists_an_event_once_across_slots() {
        let timetable = timetable_with(vec![
            vec![(
                room("Room1"),
                EventOverlap::Beginning {
                    event: event(1, "Room1"),
                    slot_coverage: 2,
                },
            )],
            vec![(room("Room1"), EventOverlap::End(event(1, "Room1")))],
        ]);

        let ids: Vec<EventId> = timetable.unique_events().iter().map(|e| e.id).collect();

        assert_eq!(ids, vec![EventId::new(2024, 1)]);
    }

    #[test]
    fn test_unique_streams_are_sorted_and_listed_once() {
        let timetable = timetable_with(vec![
            vec![
                (room("RoomB"), EventOverlap::Middle(event(1, "RoomB"))),
                (room("RoomA"), EventOverlap::Middle(event(2, "RoomA"))),
            ],
            vec![(room("RoomB"), EventOverlap::Middle(event(1, "RoomB")))],
        ]);

        assert_eq!(
            timetable.unique_streams(),
            vec![room("RoomA"), room("RoomB")]
        );
    }

    #[test]
    fn test_event_overlap_gives_its_event_for_each_variant() {
        let overlaps = [
            EventOverlap::Beginning {
                event: event(1, "Room1"),
                slot_coverage: 3,
            },
            EventOverlap::Middle(event(2, "Room1")),
            EventOverlap::End(event(3, "Room1")),
        ];

        let ids: Vec<EventId> = overlaps.iter().map(|o| o.event().id).collect();

        assert_eq!(
            ids,
            vec![
                EventId::new(2024, 1),
                EventId::new(2024, 2),
                EventId::new(2024, 3)
            ]
        );
    }
}
