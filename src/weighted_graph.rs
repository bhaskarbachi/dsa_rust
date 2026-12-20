use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

#[derive(Debug, PartialEq)]
pub enum WeightedGraphError {
    InvalidVertexID,
}

pub type VertexId = usize;
pub type Weight = u32;

pub struct WeightedVertex<T> {
    pub value: T,
    pub adjacent_vertices: HashMap<VertexId, Weight>,
}

impl<T> WeightedVertex<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            adjacent_vertices: HashMap::new(),
        }
    }

    pub fn add_adjacent_vertex(&mut self, vertex: VertexId, weight: Weight) {
        self.adjacent_vertices.insert(vertex, weight);
    }
}

pub struct WeightedGraph<T> {
    vertices: Vec<WeightedVertex<T>>,
}

impl<T> WeightedGraph<T> {
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
        }
    }

    /// Add vertex and returns it id (its index in Vec).
    pub fn add_vertex(&mut self, value: T) -> VertexId {
        self.vertices.push(WeightedVertex::new(value));
        self.vertices.len() - 1
    }

    /// Add directed Edge to Graph.
    pub fn add_edge(
        &mut self,
        from: VertexId,
        to: VertexId,
        weight: Weight,
    ) -> Result<(), WeightedGraphError> {
        if from >= self.vertices.len() || to >= self.vertices.len() {
            return Err(WeightedGraphError::InvalidVertexID);
        }
        self.vertices[from].add_adjacent_vertex(to, weight);

        Ok(())
    }

    /// Undirected edge: the same weight in both directions.
    pub fn add_undirected_edge(
        &mut self,
        from: VertexId,
        to: VertexId,
        weight: Weight,
    ) -> Result<(), WeightedGraphError> {
        self.add_edge(from, to, weight)?;
        self.add_edge(to, from, weight)
    }

    /// Dijkstra's algorithm from `start`: find distance from start to all other vertices in graph.
    /// Returns (distances, predecessors), both indexed by vertex id:
    ///  - dist[v] = Some(shortest distance) or None if unreachable
    ///  - prev[v] = vertex we came from on the shortest path to v
    pub fn dijkstra(
        &self,
        start: VertexId,
    ) -> Result<(Vec<Option<Weight>>, Vec<Option<VertexId>>), WeightedGraphError> {
        let n = self.vertices.len();
        if start >= n {
            return Err(WeightedGraphError::InvalidVertexID);
        }

        let mut dist: Vec<Option<Weight>> = vec![None; n];
        let mut prev: Vec<Option<VertexId>> = vec![None; n];

        dist[start] = Some(0);

        // BinaryHeap is a max-heap, so wrap entries in Reverse to pop the
        // smallest distance first. Tuples compare by distance, then id.
        let mut heap = BinaryHeap::new();

        //stores distance from start and city id(heap sorts basedon distance)
        heap.push(Reverse((0, start)));

        while let Some(Reverse((d, id))) = heap.pop() {
            // Stale entry: we already found a shorter way to `id` after
            // this one was pushed (the heap can't remove old entries).
            if let Some(best) = dist[id]
                && d > best
            {
                continue;
            }

            //iterate over adjacent nodes
            for (&next, &weight) in self.vertices[id].adjacent_vertices.iter() {
                // find distance from start
                let Some(new_dist) = d.checked_add(weight) else {
                    continue;
                };
                // is this new route or better than the already known?
                if dist[next].is_none_or(|best| new_dist < best) {
                    //store new distance and where it comes from
                    dist[next] = Some(new_dist);
                    prev[next] = Some(id);
                    heap.push(Reverse((new_dist, next)));
                }
            }
        }

        Ok((dist, prev))
    }

    /// Shortest path from `start` to `end`.
    /// Returns Ok(None) if `end` is unreachable, otherwise
    /// Ok(Some((total_weight, vertex ids from start to end))).
    pub fn shortest_path(
        &self,
        start: VertexId,
        end: VertexId,
    ) -> Result<Option<(Weight, Vec<VertexId>)>, WeightedGraphError> {
        if end >= self.vertices.len() || start >= self.vertices.len() {
            return Err(WeightedGraphError::InvalidVertexID);
        }

        let (dist, prev) = self.dijkstra(start)?;

        let total = match dist[end] {
            Some(d) => d,
            None => return Ok(None),
        };

        // Walk predecessors backwards from `end`, then reverse.
        let mut path = vec![end];
        let mut curr = end;
        while let Some(p) = prev[curr] {
            path.push(p);
            curr = p;
        }

        path.reverse();
        Ok(Some((total, path)))
    }
}

impl<T> Default for WeightedGraph<T> {
    fn default() -> Self {
        Self::new()
    }
}
