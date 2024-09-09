use std::collections::VecDeque;

#[derive(Debug)]
pub enum BoundQueueError {
    Full,
}

pub struct BoundQueue<T> {
    inner: VecDeque<T>,
}

impl<T> BoundQueue<T> {
    pub fn new(size: usize) -> Self {
        Self {
            inner: VecDeque::with_capacity(size),
        }
    }

    fn guard_full(&self) -> Result<(), BoundQueueError> {
        if self.inner.len() == self.inner.capacity() {
            return Err(BoundQueueError::Full);
        }
        Ok(())
    }

    pub fn push_front(&mut self, v: T) -> Result<(), BoundQueueError> {
        self.guard_full()?;

        self.inner.push_front(v);
        Ok(())
    }

    pub fn push_back(&mut self, v: T) -> Result<(), BoundQueueError> {
        self.guard_full()?;

        self.inner.push_back(v);
        Ok(())
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.inner.pop_front()
    }

    pub fn pop_back(&mut self) -> Option<T> {
        self.inner.pop_back()
    }
}
