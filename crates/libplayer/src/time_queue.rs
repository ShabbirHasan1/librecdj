use std::borrow::BorrowMut;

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

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub enum TimeQueueItem<T> {
    Zone(Zone),
    Item(T),
}

impl<T> TimeQueueItem<T> {
    pub fn is_zone(&self) -> bool {
        if let Self::Zone(_) = &self {
            return true;
        }
        false
    }
    pub fn into_mut_zone(&mut self) -> &mut Zone {
        match self {
            TimeQueueItem::Zone(ref mut zone) => zone,
            TimeQueueItem::Item(_) => panic!("Not a zone"),
        }
    }
    pub fn into_zone(&self) -> &Zone {
        match self {
            TimeQueueItem::Zone(ref zone) => zone,
            TimeQueueItem::Item(_) => panic!("Not a zone"),
        }
    }

    pub fn from_item(item: T) -> Self {
        TimeQueueItem::Item(item)
    }
}

impl<T> From<Zone> for TimeQueueItem<T> {
    fn from(value: Zone) -> Self {
        TimeQueueItem::Zone(value)
    }
}

#[derive(Debug, PartialEq)]
pub enum TimeQueueError {
    InsertError(String),
    Full,
}

struct TimeQueue<T> {
    queue: Vec<TimeQueueItem<T>>,
}

pub type Result<T> = std::result::Result<T, TimeQueueError>;

impl<T> TimeQueue<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            queue: Vec::with_capacity(capacity),
        }
    }

    pub fn filter_zones<'a>(
        &'a self,
    ) -> std::iter::Map<
        std::iter::Filter<
            std::iter::Enumerate<std::slice::Iter<TimeQueueItem<T>>>,
            impl FnMut(&(usize, &'a TimeQueueItem<T>)) -> bool,
        >,
        impl FnMut((usize, &'a TimeQueueItem<T>)) -> (usize, &'a Zone),
    > {
        self.queue
            .iter()
            .enumerate()
            .filter(|(_i, item)| item.is_zone())
            .map(|(i, item)| (i, item.into_zone()))
    }

    fn append_to_zone(&mut self, zone_index: usize, item: T) -> Result<usize> {
        if self.queue.len() > self.queue.capacity() - 1 {
            return Err(TimeQueueError::Full);
        }
        let insert_index;
        match self.queue.get_mut(zone_index) {
            Some(TimeQueueItem::Zone(Zone {
                time: _,
                ref mut len_items,
            })) => {
                insert_index = zone_index + *len_items + 1;
                *len_items += 1;
            }
            _ => panic!("Not a zone"),
        }

        self.queue.insert(insert_index, TimeQueueItem::Item(item));
        Ok(insert_index)
    }

    fn insert_new_zone(&mut self, insert_index: usize, time: u32, item: T) -> Result<usize> {
        if self.queue.len() > self.queue.capacity() - 2 {
            return Err(TimeQueueError::Full);
        }
        self.queue.insert(
            insert_index,
            TimeQueueItem::Zone(Zone { time, len_items: 1 }),
        );
        let insert_index_item = insert_index + 1;
        self.queue
            .insert(insert_index_item, TimeQueueItem::Item(item));
        Ok(insert_index_item)
    }
    pub fn insert(&mut self, time: u32, item: T) -> Result<usize> {
        if self.queue.is_empty() {
            return self.insert_new_zone(0, time, item);
        }

        // Find closest zone
        let mut closest_zone_index: usize = 0;
        for (i, zone) in self.filter_zones().rev() {
            closest_zone_index = i;
            if zone.time == time {
                break;
            } else if zone.time < time {
                break;
            }
        }

        let closest_zone_time = unsafe { self.queue.get_unchecked_mut(closest_zone_index) }
            .into_zone()
            .time;

        // Check if we can append to existing zone
        if closest_zone_time == time {
            return self.append_to_zone(closest_zone_index, item);
        }

        // We need to insert a new zone
        let closest_zone_len_items = unsafe { self.queue.get_unchecked_mut(closest_zone_index) }
            .into_zone()
            .len_items;
        self.insert_new_zone(closest_zone_index + closest_zone_len_items + 1, time, item)
    }

    pub fn clear(&mut self) {
        self.queue.clear()
    }

    pub fn iter(&self) -> std::slice::Iter<TimeQueueItem<T>> {
        self.queue.iter()
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Deref;

    use assert_no_alloc::*;
    use chrono::TimeZone;

    use crate::time_queue::{TimeQueue, TimeQueueError, TimeQueueItem, Zone};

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
                .iter()
                .map(|x| *x)
                .collect::<Vec<TimeQueueItem<Event>>>(),
            vec![Zone::new(0, 1).into(), TimeQueueItem::from_item(Event::Foo)]
        );
        assert_no_alloc(|| {
            queue
                .insert(128, Event::Bar)
                .expect("Failed inserting event");
        });

        assert_eq!(
            queue
                .iter()
                .map(|x| *x)
                .collect::<Vec<TimeQueueItem<Event>>>(),
            vec![
                Zone::new(0, 1).into(),
                TimeQueueItem::from_item(Event::Foo),
                Zone::new(128, 1).into(),
                TimeQueueItem::from_item(Event::Bar)
            ]
        );

        assert_no_alloc(|| {
            queue
                .insert(1, Event::FooBar)
                .expect("Failed inserting event");
        });

        assert_eq!(
            queue
                .iter()
                .map(|x| *x)
                .collect::<Vec<TimeQueueItem<Event>>>(),
            vec![
                Zone::new(0, 1).into(),
                TimeQueueItem::from_item(Event::Foo),
                Zone::new(1, 1).into(),
                TimeQueueItem::from_item(Event::FooBar),
                Zone::new(128, 1).into(),
                TimeQueueItem::from_item(Event::Bar)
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
                .iter()
                .map(|x| *x)
                .collect::<Vec<TimeQueueItem<Event>>>(),
            vec![
                Zone::new(0, 2).into(),
                TimeQueueItem::from_item(Event::Foo),
                TimeQueueItem::from_item(Event::FooBar),
                Zone::new(1, 1).into(),
                TimeQueueItem::from_item(Event::FooBar),
                Zone::new(128, 1).into(),
                TimeQueueItem::from_item(Event::Bar)
            ]
        );

        // Queue is full, so this should fail
        assert_no_alloc(|| {
            matches!(queue.insert(0, Event::FooBar), Err(TimeQueueError::Full));
        });

        queue.clear();

        assert_eq!(
            queue
                .iter()
                .map(|x| *x)
                .collect::<Vec<TimeQueueItem<Event>>>(),
            vec![]
        );
    }
}
