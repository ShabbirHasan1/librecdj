use std::{
    borrow::{Borrow, BorrowMut},
    cell::RefCell,
    iter::{Enumerate, Filter, FilterMap, Map, Rev},
    slice::Iter,
};

use symphonia::core::conv::IntoSample;

#[derive(Debug, PartialEq)]
pub enum TimeQueueError {
    InsertError(String),
    Full,
}

pub type Result<T> = std::result::Result<T, TimeQueueError>;

#[derive(Debug, PartialEq, Eq, Clone)]
enum TimeQueueElement<T>
where
    T: Clone,
{
    Zone(Zone),
    Item(Option<T>),
}

impl<T> TimeQueueElement<T>
where
    T: Copy,
{
    pub fn from_item(item: T) -> Self {
        Self::Item(Some(item))
    }
    pub fn is_zone(&self) -> bool {
        matches!(self, Self::Zone(_))
    }
}
impl<T> From<Zone> for TimeQueueElement<T>
where
    T: Copy,
{
    fn from(zone: Zone) -> Self {
        TimeQueueElement::Zone(zone)
    }
}

/// A queue which holds timed items.
/// Time is represended as u32, representing time in samples
/// A queue is divided into different time zones, each zone can
/// hold multiple items with the same time.
struct TimeQueue<T>
where
    T: Copy,
{
    queue: RefCell<Vec<TimeQueueElement<T>>>,
}

impl<T> TimeQueue<T>
where
    T: Copy,
{
    pub fn new(size: usize) -> Self {
        Self {
            queue: RefCell::new(Vec::with_capacity(size)),
        }
    }
    /// Insert a new [`Zone`]
    fn insert_new_zone(&mut self, insert_index: usize, time: u32, item: T) -> Result<usize> {
        let mut queue = self.queue.borrow_mut();
        if queue.len() > queue.capacity() - 2 {
            return Err(TimeQueueError::Full);
        }
        queue.insert(
            insert_index,
            TimeQueueElement::Zone(Zone { time, len_items: 1 }),
        );
        let insert_index_item = insert_index + 1;
        queue.insert(insert_index_item, TimeQueueElement::Item(Some(item)));
        Ok(insert_index_item)
    }
    /// Append an item to existing [`Zone`].
    /// Panics in case [`zone_index`] doesn't point to a [`TimeQueueItem::Zone`]
    fn append_to_zone(&mut self, zone_index: usize, item: T) -> Result<usize> {
        let mut queue = self.queue.borrow_mut();
        if queue.len() > queue.capacity() - 1 {
            return Err(TimeQueueError::Full);
        }
        let insert_index;
        match queue.get_mut(zone_index) {
            Some(TimeQueueElement::Zone(Zone {
                time: _,
                ref mut len_items,
            })) => {
                insert_index = zone_index + *len_items + 1;
                *len_items += 1;
            }
            _ => panic!("Not a zone"),
        }

        queue.insert(insert_index, TimeQueueElement::Item(Some(item)));
        Ok(insert_index)
    }

    fn find_closest_zone(&self, time: u32) -> Option<(usize, Zone)> {
        // Find closest zone
        let mut closest_zone_index: Option<usize> = None;
        for (i, zone) in self
            .queue
            .borrow()
            .iter()
            .enumerate()
            .rev()
            .filter_map(|(index, e)| match e {
                TimeQueueElement::Zone(zone) => Some((index, zone)),
                TimeQueueElement::Item(_) => None,
            })
        {
            closest_zone_index = Some(i);
            if zone.time == time {
                break;
            } else if zone.time < time {
                break;
            }
        }

        let closest_zone_index = match closest_zone_index {
            Some(closest_zone_index) => closest_zone_index,
            None => return None,
        };

        let closest_zone = match self.queue.borrow().get(closest_zone_index) {
            Some(TimeQueueElement::Zone(zone)) => zone.clone(),
            _ => unreachable!("This is a bug. This should always be a Zone element."),
        };

        Some((closest_zone_index, closest_zone))
    }

    pub fn insert(&mut self, time: u32, item: T) -> Result<usize> {
        let is_empty = self.queue.borrow().is_empty();
        if is_empty {
            return self.insert_new_zone(0, time, item);
        }

        // Find closest zone
        let (closest_zone_index, closest_zone) = self.find_closest_zone(time).expect("This should not happen. If the queue is not empty there should always be a closest zone");

        // Check if we can append to an existing zone
        if closest_zone.time == time {
            return self.append_to_zone(closest_zone_index, item);
        }

        // We need to insert a new zone
        self.insert_new_zone(closest_zone_index + closest_zone.len_items + 1, time, item)
    }

    pub fn get_zone(&self, zone_index: usize) -> Option<Zone> {
        match self.queue.borrow().get(zone_index) {
            Some(TimeQueueElement::Zone(zone)) => Some(*zone),
            _ => None,
        }
    }

    pub fn take_item(&self, index: usize) -> Option<T> {
        match self.queue.borrow_mut().get(index) {
            Some(TimeQueueElement::Item(mut item)) => item.take(),
            _ => None,
        }
    }

    pub fn reset(&mut self) {
        self.queue.borrow_mut().clear()
    }

    pub fn inner(&self) -> &RefCell<Vec<TimeQueueElement<T>>> {
        &self.queue
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
struct Zone {
    pub time: u32,
    pub len_items: usize,
}

impl Zone {
    pub fn new(time: u32, len_items: usize) -> Self {
        Self { time, len_items }
    }
}

#[cfg(test)]
mod tests {
    use std::{borrow::Borrow, ops::Deref};

    use assert_no_alloc::*;
    use chrono::TimeZone;

    use crate::time_queue::{TimeQueue, TimeQueueElement, TimeQueueError, Zone};

    #[cfg(debug_assertions)] // required when disable_release is set (default)
    #[global_allocator]
    static A: AllocDisabler = AllocDisabler;

    #[test]
    fn check_time_queue() {
        let mut queue = TimeQueue::new(7);

        #[derive(Debug, PartialEq, Eq, Copy, Clone)]
        enum Event {
            Foo,
            Bar,
            FooBar,
        }

        assert_no_alloc(|| {
            queue.insert(0, Event::Foo).expect("Failed inserting event");
        });
        assert_eq!(
            queue
                .inner()
                .borrow()
                .iter()
                .map(|e| e.to_owned())
                .collect::<Vec<TimeQueueElement<Event>>>(),
            vec![
                Zone::new(0, 1).into(),
                TimeQueueElement::from_item(Event::Foo)
            ]
        );
        assert_no_alloc(|| {
            queue
                .insert(128, Event::Bar)
                .expect("Failed inserting event");
        });

        assert_eq!(
            queue
                .inner()
                .borrow()
                .iter()
                .map(|e| e.to_owned())
                .collect::<Vec<TimeQueueElement<Event>>>(),
            vec![
                Zone::new(0, 1).into(),
                TimeQueueElement::from_item(Event::Foo),
                Zone::new(128, 1).into(),
                TimeQueueElement::from_item(Event::Bar)
            ]
        );

        assert_no_alloc(|| {
            queue
                .insert(1, Event::FooBar)
                .expect("Failed inserting event");
        });

        assert_eq!(
            queue
                .inner()
                .borrow()
                .iter()
                .map(|e| e.to_owned())
                .collect::<Vec<TimeQueueElement<Event>>>(),
            vec![
                Zone::new(0, 1).into(),
                TimeQueueElement::from_item(Event::Foo),
                Zone::new(1, 1).into(),
                TimeQueueElement::from_item(Event::FooBar),
                Zone::new(128, 1).into(),
                TimeQueueElement::from_item(Event::Bar)
            ]
        );

        // Only 1 slot is free, so inserting an Item in a not yet existing
        // Zone should fail
        assert_no_alloc(|| {
            matches!(queue.insert(130, Event::FooBar), Err(TimeQueueError::Full));
        });

        assert_no_alloc(|| {
            queue
                .insert(0, Event::FooBar)
                .expect("Failed inserting event");
        });

        assert_eq!(
            queue
                .inner()
                .borrow()
                .iter()
                .map(|e| e.to_owned())
                .collect::<Vec<TimeQueueElement<Event>>>(),
            vec![
                Zone::new(0, 2).into(),
                TimeQueueElement::from_item(Event::Foo),
                TimeQueueElement::from_item(Event::FooBar),
                Zone::new(1, 1).into(),
                TimeQueueElement::from_item(Event::FooBar),
                Zone::new(128, 1).into(),
                TimeQueueElement::from_item(Event::Bar)
            ]
        );

        // Queue is full, so this should fail
        assert_no_alloc(|| {
            matches!(queue.insert(0, Event::FooBar), Err(TimeQueueError::Full));
        });

        // assert_no_alloc(|| {
        //     let mut zone_iter = queue.iter_zipped_zones();
        //     let (curr_zone, next_zone) = zone_iter.next();
        // });

        queue.reset();

        // assert_eq!(
        //     queue
        //         .raw_iter()
        //         .filter_map(|x| *x)
        //         .collect::<Vec<TimeQueueElement<Event>>>(),
        //     vec![]
        // );
    }
}
