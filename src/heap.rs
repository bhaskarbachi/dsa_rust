#[derive(Debug)]
pub struct Heap<T> {
    data: Vec<T>,
}

impl<T> Heap<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn peek(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn last_node(&self) -> Option<&T> {
        self.data.last()
    }

    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    fn left_child_index(&self, index: usize) -> Option<usize> {
        let lci = index * 2 + 1;
        if lci < self.len() { Some(lci) } else { None }
    }

    fn right_child_index(&self, index: usize) -> Option<usize> {
        let rci = index * 2 + 2;
        if rci < self.len() { Some(rci) } else { None }
    }

    fn parent_index(index: usize) -> usize {
        (index - 1) / 2
    }
}

impl<T: Ord> Heap<T> {
    // insert element as last node then trickle up to appropriate place.
    pub fn insert(&mut self, value: T) {
        // insert value at end of array first(means in heap ds it is last node).
        self.data.push(value);

        // index of newly inserted value node and its parent node.
        let mut trickle_up_index = self.data.len() - 1;

        // trickle up process: if new value is greater than parent value swap them
        // until it is root or new values is less than or equal to parent value.
        while trickle_up_index > 0 {
            let parent_value_index = Self::parent_index(trickle_up_index);
            if self.data[trickle_up_index] <= self.data[parent_value_index] {
                break;
            }

            self.data.swap(trickle_up_index, parent_value_index);

            // update new value node index.
            trickle_up_index = parent_value_index;
        }
    }

    // delete and return root node and root node replaced by last node value and
    // new root node trickle down to appropriate place.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        //replace root node with last node
        let removed = self.data.swap_remove(0);

        // index of the value being trickled down (starts at root)
        let mut trickle_down_index = 0;

        // repeat swapping trickle down value until it has greater value child
        while let Some(gci) = self.greater_child_index(trickle_down_index) {
            //greater child value must greater than trickle down value
            if self.data[gci] <= self.data[trickle_down_index] {
                break;
            }

            self.data.swap(trickle_down_index, gci);
            //update trickle down index
            trickle_down_index = gci;
        }

        Some(removed)
    }

    /// returns greater child index of its childs
    fn greater_child_index(&self, index: usize) -> Option<usize> {
        match (self.left_child_index(index), self.right_child_index(index)) {
            //left and right side childs present
            (Some(lci), Some(rci)) => {
                if self.data[lci] > self.data[rci] {
                    Some(lci)
                } else {
                    Some(rci)
                }
            }
            //left side child only
            (Some(lci), None) => Some(lci),
            //right side child can't exist without left child in complete trees like heap
            _ => None,
        }
    }
}

impl<T> Default for Heap<T> {
    fn default() -> Self {
        Self::new()
    }
}
