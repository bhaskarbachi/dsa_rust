use std::collections::VecDeque;

#[derive(Debug)]
pub enum GraphError {
    InvalidVertexID,
}

pub type VertexId = usize;

pub struct Vertex<T> {
    //vertext data
    pub value: T,
    //list of ids for adjacent connections
    pub adjacent_vertices: Vec<VertexId>,
}

pub struct Graph<T> {
    //list of all vertexes
    vertices: Vec<Vertex<T>>,
}

impl<T> Graph<T> {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
        }
    }

    /// add vertex to graph and return vertex id of this vertex
    pub fn add_vertex(&mut self, value: T) -> VertexId {
        self.vertices.push(Vertex {
            value,
            adjacent_vertices: Vec::new(),
        });

        self.vertices.len() - 1
    }

    // it adds one direction connection
    // pub fn add_adjacent_vertex(&mut self, from: VertexId, to: VertexId) {
    //     self.vertices[from].adjacent_vertices.push(to);
    // }

    // it add cyclical connection
    pub fn add_adjacent_vertex(&mut self, from: VertexId, to: VertexId) -> Result<(), GraphError> {
        if from >= self.vertices.len() || to >= self.vertices.len() {
            return Err(GraphError::InvalidVertexID);
        }
        if !self.vertices[from].adjacent_vertices.contains(&to) {
            self.vertices[from].adjacent_vertices.push(to);
        }
        if !self.vertices[to].adjacent_vertices.contains(&from) {
            self.vertices[to].adjacent_vertices.push(from);
        }
        Ok(())
    }

    pub fn neighbors(&self, id: VertexId) -> impl Iterator<Item = &Vertex<T>> {
        self.vertices[id]
            .adjacent_vertices
            .iter()
            .map(|&id| &self.vertices[id])
    }

    /// Depth-first search from `start` (iterative version).
    /// Returns the vertex ids in the order they were visited.
    /// Note: neighbours are explored in reverse adjacency-list order,
    /// since the stack is LIFO(use iter().rev at iteration to adjacency-list order).
    pub fn dfs(&self, start: VertexId) -> Result<Vec<VertexId>, GraphError> {
        if start >= self.vertices.len() {
            return Err(GraphError::InvalidVertexID);
        }

        // LIFO stack: the most recently discovered vertex is explored next,
        // which makes the search go deep before going wide (BFS uses a FIFO queue).
        let mut stack = vec![start];

        // Prevents infinite loops on cyclic graphs. A Vec<bool> works because ids
        // are indices; use a HashSet if ids aren't contiguous.
        let mut visited = vec![false; self.vertices.len()];

        // Order in which vertices were visited.
        let mut order = Vec::new();

        while let Some(id) = stack.pop() {
            // skip visited nodes
            if visited[id] {
                continue;
            }

            // Mark as visited when popped.
            visited[id] = true;

            // "Process" the vertex: here we just record the order.
            order.push(id);

            // Push unvisited neighbours (the check is an optimisation that
            // avoids needless duplicates on the stack).
            for &next in self.vertices[id].adjacent_vertices.iter() {
                if !visited[next] {
                    stack.push(next);
                }
            }
        }

        Ok(order)
    }

    /// Breadth-first search from `start`.
    /// Returns the vertex ids in the order they were visited
    /// (all vertices at distance 1, then distance 2, and so on).
    pub fn bfs(&self, start: VertexId) -> Result<Vec<VertexId>, GraphError> {
        if start >= self.vertices.len() {
            return Err(GraphError::InvalidVertexID);
        }

        // FIFO queue: the earliest discovered vertex is processed first,
        // so we finish a whole level before going one level deeper
        // (DFS uses a LIFO stack to go deep instead).
        let mut queue = VecDeque::new();

        // Prevents infinite loops on cyclic graphs. A Vec<bool> works because ids
        // are indices; use a HashSet if ids aren't contiguous.
        let mut visited = vec![false; self.vertices.len()];

        // Order in which vertices were visited.
        let mut order = Vec::new();

        // Mark as visited when enqueued (not when dequeued), so a vertex
        // can never be added to the queue twice.
        visited[start] = true;
        queue.push_back(start);

        while let Some(id) = queue.pop_front() {
            // "Process" the vertex: here we just record the order.
            order.push(id);

            // Enqueue unvisited neighbours, marking them immediately.
            for &next in self.vertices[id].adjacent_vertices.iter() {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }
        Ok(order)
    }
}

impl<T> Default for Graph<T> {
    fn default() -> Self {
        Self::new()
    }
}
