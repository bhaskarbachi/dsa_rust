use std::collections::VecDeque;

pub struct Queue<T> {
    data: VecDeque<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self {
            data: VecDeque::new(),
        }
    }

    pub fn enqueue(&mut self, val: T) {
        self.data.push_back(val);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.data.pop_front()
    }
}
