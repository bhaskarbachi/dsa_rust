#[derive(Debug)]
pub enum LinkedListError {
    InvalidIndex(usize),
    ValueNotPresent,
}

struct Node<T> {
    data: T,
    next: Option<Box<Node<T>>>,
}

pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        let mut curr = self.head.take();
        while let Some(mut node) = curr {
            curr = node.next.take();
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for LinkedList<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut curr = &self.head;
        while let Some(node) = curr {
            write!(f, "{} -> ", node.data)?;
            curr = &node.next;
        }

        write!(f, "nil")
    }
}

impl<T> LinkedList<T> {
    /// returns new Linked list
    pub fn new() -> Self {
        Self { head: None }
    }

    /// append element at end of list
    pub fn append(&mut self, data: T) {
        let new_node = Some(Box::new(Node { data, next: None }));

        let mut curr = &mut self.head;
        while let Some(node) = curr {
            curr = &mut node.next;
        }

        *curr = new_node;
    }

    /// get element at given index
    pub fn get(&self, index: usize) -> Result<&T, LinkedListError> {
        let mut i = 0;
        let mut curr = &self.head;
        while let Some(node) = curr {
            if i == index {
                return Ok(&node.data);
            }
            curr = &node.next;
            i += 1;
        }
        Err(LinkedListError::InvalidIndex(index))
    }

    // insert given value at given index
    pub fn insert(&mut self, data: T, index: usize) -> Result<(), LinkedListError> {
        let mut curr = &mut self.head;
        let mut i = 0;
        while i < index
            && let Some(node) = curr
        {
            curr = &mut node.next;
            i += 1;
        }

        //loop breakout before reaching index
        if i < index {
            return Err(LinkedListError::InvalidIndex(index));
        }

        let next = curr.take();
        let new_node = Some(Box::new(Node { data, next }));
        *curr = new_node;
        Ok(())
    }

    /// delete node at given index.
    pub fn delete(&mut self, index: usize) -> Result<(), LinkedListError> {
        let mut curr = &mut self.head;
        let mut i = 0;
        while i < index
            && let Some(node) = curr
        {
            curr = &mut node.next;
            i += 1;
        }

        let node = curr.take().ok_or(LinkedListError::InvalidIndex(index))?;
        *curr = node.next;
        Ok(())
    }
}

impl<T: PartialEq> LinkedList<T> {
    /// returns the index of the first element equal to `value`
    pub fn find_index(&self, data: &T) -> Result<usize, LinkedListError> {
        let mut curr = &self.head;
        let mut i = 0;
        while let Some(node) = curr {
            if &node.data == data {
                return Ok(i);
            }
            curr = &node.next;
            i += 1;
        }
        Err(LinkedListError::ValueNotPresent)
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}
