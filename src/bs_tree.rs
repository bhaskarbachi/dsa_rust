use core::fmt;
use std::cmp::Ordering;

type Link<T> = Option<Box<Node<T>>>;

#[derive(Debug)]
struct Node<T> {
    data: T,
    left_child: Link<T>,
    right_child: Link<T>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Self {
            data,
            left_child: None,
            right_child: None,
        }
    }
}

/// BSTree represents binary search tree data structure.
pub struct BSTree<T> {
    root: Link<T>,
}

impl<T> Drop for BSTree<T> {
    fn drop(&mut self) {
        let mut stack: Vec<Box<Node<T>>> = self.root.take().into_iter().collect();
        while let Some(mut n) = stack.pop() {
            stack.extend(n.left_child.take());
            stack.extend(n.right_child.take());
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum BstError {
    ValueNotFound,
}

impl fmt::Display for BstError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BstError::ValueNotFound => write!(f, "value not found"),
        }
    }
}

impl std::error::Error for BstError {}

impl<T> Default for BSTree<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Iter<'a, T> {
    stack: Vec<&'a Node<T>>,
}

impl<'a, T> Iter<'a, T> {
    fn push_left(&mut self, mut curr: Option<&'a Node<T>>) {
        while let Some(node) = curr {
            self.stack.push(node);
            curr = node.left_child.as_deref();
        }
    }
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        self.push_left(node.right_child.as_deref());
        Some(&node.data)
    }
}

impl<T> BSTree<T> {
    pub fn new() -> Self {
        Self { root: None }
    }

    /// Iterate over values in ascending order(left, node, right).
    pub fn iter(&self) -> Iter<'_, T> {
        let mut it = Iter { stack: Vec::new() };
        it.push_left(self.root.as_deref());
        it
    }
}

impl<T: fmt::Display> fmt::Display for BSTree<T> {
    /// Writes values in ascending order, space separated.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut it = self.iter();
        if let Some(first) = it.next() {
            write!(f, "{first}")?;
            for v in it {
                write!(f, " {v}")?;
            }
        }
        Ok(())
    }
}

impl<T: Ord> BSTree<T> {
    /// find node with given data return that data.
    pub fn find(&self, value: &T) -> Option<&T> {
        let mut curr = self.root.as_deref();
        while let Some(node) = curr {
            curr = match value.cmp(&node.data) {
                Ordering::Equal => return Some(&node.data),
                Ordering::Less => node.left_child.as_deref(),
                Ordering::Greater => node.right_child.as_deref(),
            };
        }
        None
    }

    /// insert value in tree, return false if duplicate found.
    pub fn insert(&mut self, value: T) -> bool {
        let mut curr = &mut self.root;

        while let Some(node) = curr {
            curr = match value.cmp(&node.data) {
                Ordering::Equal => return false, //duplicate
                Ordering::Less => &mut node.left_child,
                Ordering::Greater => &mut node.right_child,
            }
        }

        //insert at empty place
        *curr = Some(Box::new(Node::new(value)));
        true
    }

    /// Removes `value` from the tree. Returns BstError::ValueNotFound if it was not present.
    pub fn delete(&mut self, value: &T) -> Result<(), BstError> {
        // walk down to the slot (the Option) that holds the node
        let mut cur = &mut self.root;
        while let Some(ord) = cur.as_ref().map(|n| value.cmp(&n.data)) {
            if ord == Ordering::Equal {
                break;
            }

            let node = cur.as_mut().unwrap();
            cur = if ord == Ordering::Less {
                &mut node.left_child
            } else {
                &mut node.right_child
            }
        }

        let Some(mut node) = cur.take() else {
            return Err(BstError::ValueNotFound);
        };

        *cur = match (node.left_child.take(), node.right_child.take()) {
            (left, None) => left,   // leaf or only a left child
            (None, right) => right, // only a right child
            // replace with the in-order successor (smallest value in the right subtree)
            (left, right) => {
                node.left_child = left;
                node.right_child = right;
                node.data =
                    Self::pop_min(&mut node.right_child).expect("right subtree is non-empty");
                Some(node)
            }
        };
        Ok(())
    }

    /// Removes the smallest node of the subtree in `cur` and returns its value.
    fn pop_min(mut cur: &mut Link<T>) -> Option<T> {
        // find minimum value node: move until left child has no left child
        while cur.as_ref()?.left_child.is_some() {
            cur = &mut cur.as_mut()?.left_child;
        }
        //take out min node values from tree
        let Node {
            data, right_child, ..
        } = *cur.take()?;
        // our min's node's right subtree into our min place(last left leaf)
        *cur = right_child;
        //send back our minimum value(last left leaf value)
        Some(data)
    }
}
