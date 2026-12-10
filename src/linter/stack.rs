/// stack data structure
#[derive(Debug)]
pub struct Stack<T> {
    data: Vec<T>,
}

impl<T> Stack<T> {
    /// return new empty stack
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// add element into stack (last index)
    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    /// remove and return elemnt from stack (last index)
    pub fn pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    /// reurn last element from stack without removing from stack
    pub fn peek(&self) -> Option<&T> {
        self.data.last()
    }

    /// returns size of stack
    pub fn size(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}
