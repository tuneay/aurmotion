//! The least solution (`spec/03` §6 step 3): every anchor takes the weight of the longest
//! path from `film.start`. The values are defined by the graph alone; the queue order below
//! only decides how fast they are found.

use std::collections::VecDeque;

use crate::graph::Graph;

/// The graph's edges as adjacency lists, ready for repeated searches as edges are added.
pub(crate) struct Search {
    out: Vec<Vec<(usize, i128)>>,
    origin: usize,
}

impl Search {
    pub(crate) fn new(graph: &Graph) -> Search {
        let mut out = vec![Vec::new(); graph.anchors.len()];
        for e in &graph.edges {
            out[e.from].push((e.to, e.weight));
        }
        Search {
            out,
            origin: graph.origin,
        }
    }

    /// Adds `to ≥ from + weight`. A parallel edge is harmless: only the largest bound counts.
    pub(crate) fn add(&mut self, from: usize, to: usize, weight: i128) {
        self.out[from].push((to, weight));
    }

    /// The longest-path values from scratch.
    pub(crate) fn least(&self) -> Result<Vec<i128>, Option<usize>> {
        let n = self.out.len();
        let mut value = vec![None; n];
        value[self.origin] = Some(0);
        self.run(value, &[self.origin])
    }

    /// The longest-path values after edges were added. `start` is the least solution before
    /// them and `changed` the tails of the new edges: every older edge already holds in
    /// `start`, so the search only has to start there.
    pub(crate) fn resume(
        &self,
        start: &[i128],
        changed: &[usize],
    ) -> Result<Vec<i128>, Option<usize>> {
        self.run(start.iter().copied().map(Some).collect(), changed)
    }

    /// FIFO label correcting. It runs in phases like Bellman–Ford's rounds and a vertex joins
    /// the queue at most once per phase. Without a positive cycle the values settle within n
    /// phases: the vertex `k` steps along an optimal path after its last already-right vertex
    /// is right after phase k. So a vertex queued more than n + 1 times proves a positive cycle.
    ///
    /// On failure, the length of a cycle in the predecessor graph if one is found: a bound for
    /// the cycle search, nothing more. A vertex no path reaches keeps 0; a validated document
    /// has none (`spec/03` §6).
    fn run(
        &self,
        mut value: Vec<Option<i128>>,
        seeds: &[usize],
    ) -> Result<Vec<i128>, Option<usize>> {
        let n = self.out.len();
        let mut queue: VecDeque<usize> = VecDeque::new();
        let mut queued = vec![false; n];
        let mut times = vec![0usize; n];
        let mut pred = vec![usize::MAX; n];
        for &v in seeds {
            if !queued[v] && value[v].is_some() {
                queued[v] = true;
                times[v] = 1;
                queue.push_back(v);
            }
        }
        while let Some(u) = queue.pop_front() {
            queued[u] = false;
            let Some(base) = value[u] else { continue };
            for &(to, weight) in &self.out[u] {
                let candidate = base + weight;
                if value[to].is_none_or(|v| candidate > v) {
                    value[to] = Some(candidate);
                    pred[to] = u;
                    if !queued[to] {
                        times[to] += 1;
                        if times[to] > n + 1 {
                            return Err(predecessor_cycle(&pred, to));
                        }
                        queued[to] = true;
                        queue.push_back(to);
                    }
                }
            }
        }
        Ok(value.into_iter().map(|v| v.unwrap_or(0)).collect())
    }
}

/// The length of the cycle `v`'s predecessor chain runs into, if it runs into one.
fn predecessor_cycle(pred: &[usize], v: usize) -> Option<usize> {
    let mut x = v;
    for _ in 0..pred.len() {
        x = *pred.get(x)?;
    }
    let mut y = *pred.get(x)?;
    let mut len = 1;
    while y != x {
        y = *pred.get(y)?;
        len += 1;
        if len > pred.len() {
            return None;
        }
    }
    Some(len)
}

/// The longest-path values of a graph, or `None` if a positive cycle makes them unbounded.
#[cfg(test)]
pub(crate) fn least(graph: &Graph, start: Option<&[i128]>) -> Option<Vec<i128>> {
    let search = Search::new(graph);
    match start {
        Some(s) => search.resume(s, &(0..s.len()).collect::<Vec<_>>()).ok(),
        None => search.least().ok(),
    }
}
