//! The reported cycle (`spec/03` §7.3): the fewest-edge positive cycle; on a tie, the one of
//! greatest weight; then the byte-order smallest start. Walk weights are exact; the chosen
//! edge for each (s, k, v) is the first maximiser in edge order.

use std::collections::VecDeque;

use crate::graph::Graph;

/// The cycle as edge indices, from its byte-order smallest anchor, in edge direction; `None`
/// if the graph has no positive cycle.
///
/// `hint` is the length of some positive cycle, if one is known: k* is at most that, so the
/// search can stop there. A wrong hint only costs a second search.
pub(crate) fn smallest_positive(graph: &Graph, hint: Option<usize>) -> Option<Vec<usize>> {
    let n = graph.anchors.len();
    if let Some(limit) = hint.filter(|&h| h < n)
        && let Some(cycle) = search(graph, limit)
    {
        return Some(cycle);
    }
    // A simple cycle has at most n edges.
    search(graph, n)
}

fn search(graph: &Graph, limit: usize) -> Option<Vec<usize>> {
    let mut walks = Walks::new(graph);
    let mut best_k = limit;
    let mut best: Option<(i128, usize)> = None;
    for s in 0..graph.anchors.len() {
        if let Some((k, w)) = walks.closing(s, best_k, None) {
            let better = match best {
                None => true,
                Some((bw, _)) => k < best_k || w > bw,
            };
            if better {
                best_k = k;
                best = Some((w, s));
            }
        }
    }
    let (_, s) = best?;
    let mut chosen = Vec::new();
    walks.closing(s, best_k, Some(&mut chosen))?;
    // Backtrack from (s, k*, s): `chosen[k-1]` holds the edge into each vertex at step k.
    let mut cycle = Vec::with_capacity(best_k);
    let mut v = s;
    for k in (1..=best_k).rev() {
        let e = chosen[k - 1]
            .iter()
            .find(|&&(to, _)| to == v)
            .map(|&(_, e)| e)?;
        cycle.push(e);
        v = graph.edges[e].from;
    }
    cycle.reverse();
    let first = cycle
        .iter()
        .enumerate()
        .min_by_key(|&(_, &e)| graph.edges[e].from)
        .map_or(0, |(i, _)| i);
    cycle.rotate_left(first);
    Some(cycle)
}

/// The walk tables, kept between start vertices; each search resets only what it touched.
struct Walks<'g> {
    graph: &'g Graph,
    incoming: Vec<Vec<usize>>,
    outgoing: Vec<Vec<usize>>,
    back: Vec<usize>,
    walk: Vec<Option<i128>>,
    next: Vec<Option<(i128, usize)>>,
}

impl<'g> Walks<'g> {
    fn new(graph: &'g Graph) -> Walks<'g> {
        let n = graph.anchors.len();
        let mut incoming = vec![Vec::new(); n];
        let mut outgoing = vec![Vec::new(); n];
        for (i, e) in graph.edges.iter().enumerate() {
            incoming[e.to].push(i);
            outgoing[e.from].push(i);
        }
        Walks {
            graph,
            incoming,
            outgoing,
            back: vec![usize::MAX; n],
            walk: vec![None; n],
            next: vec![None; n],
        }
    }

    /// The smallest k ≤ `limit` with a positive closed walk of exactly k edges from `source`,
    /// and its greatest weight. With `record`, stores each step's chosen edges as
    /// (vertex, edge) pairs.
    ///
    /// Only vertices that can still return to `source` within `limit` edges are kept:
    /// dropping the others never changes a value that can close a walk, since a predecessor
    /// of a kept vertex is itself kept one step earlier.
    fn closing(
        &mut self,
        source: usize,
        limit: usize,
        mut record: Option<&mut Vec<Vec<(usize, usize)>>>,
    ) -> Option<(usize, i128)> {
        let edges = &self.graph.edges;
        // Hops from each vertex back to the source.
        let mut reached = vec![source];
        self.back[source] = 0;
        let mut queue = VecDeque::from([source]);
        while let Some(v) = queue.pop_front() {
            if self.back[v] >= limit {
                continue;
            }
            for &i in &self.incoming[v] {
                let u = edges[i].from;
                if self.back[u] == usize::MAX {
                    self.back[u] = self.back[v] + 1;
                    reached.push(u);
                    queue.push_back(u);
                }
            }
        }
        let mut found = None;
        self.walk[source] = Some(0);
        let mut active = vec![source];
        for k in 1..=limit {
            let mut touched = Vec::new();
            for &u in &active {
                let Some(base) = self.walk[u] else { continue };
                for &i in &self.outgoing[u] {
                    let e = &edges[i];
                    if self.back[e.to] > limit - k {
                        continue;
                    }
                    let candidate = (base + e.weight, i);
                    match self.next[e.to] {
                        None => {
                            self.next[e.to] = Some(candidate);
                            touched.push(e.to);
                        }
                        Some((w, j)) if candidate.0 > w || (candidate.0 == w && i < j) => {
                            self.next[e.to] = Some(candidate);
                        }
                        Some(_) => {}
                    }
                }
            }
            for &u in &active {
                self.walk[u] = None;
            }
            for &v in &touched {
                self.walk[v] = self.next[v].map(|(w, _)| w);
            }
            if let Some(r) = record.as_deref_mut() {
                r.push(
                    touched
                        .iter()
                        .filter_map(|&v| self.next[v].map(|(_, e)| (v, e)))
                        .collect(),
                );
            }
            let closed = self.next[source].filter(|&(w, _)| w > 0);
            for &v in &touched {
                self.next[v] = None;
            }
            active = touched;
            if let Some((w, _)) = closed {
                found = Some((k, w));
                break;
            }
            if active.is_empty() {
                break;
            }
        }
        for &v in &active {
            self.walk[v] = None;
        }
        for &v in &reached {
            self.back[v] = usize::MAX;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use atelier_doc::Id;
    use proptest::prelude::*;

    use super::*;
    use crate::graph::{Dir, ORIGIN, RawEdge, Rule};
    use crate::longest::least;

    const ANCHORS: [&str; 6] = [ORIGIN, "a.start", "a.end", "b.start", "b.end", "c.start"];

    fn anchors() -> Vec<String> {
        ANCHORS.iter().map(|&a| a.to_owned()).collect()
    }

    /// Random constraints, plus `origin → v` for every vertex, as containment gives.
    fn raw(edges: &[(usize, usize, i128, u8)]) -> Vec<RawEdge> {
        let mut out: Vec<RawEdge> = (1..ANCHORS.len())
            .map(|v| RawEdge {
                from: ORIGIN.into(),
                to: ANCHORS[v].into(),
                weight: 0,
                rule: Rule::Span(Id::new("root").unwrap()),
                dir: Dir::Forward,
            })
            .collect();
        out.extend(edges.iter().map(|&(a, b, w, c)| RawEdge {
            from: ANCHORS[a].into(),
            to: ANCHORS[b].into(),
            weight: w,
            rule: Rule::Constraint(Id::new(format!("c{c}")).unwrap()),
            dir: Dir::Forward,
        }));
        out
    }

    /// Plain Bellman–Ford from the origin.
    fn reference(graph: &Graph) -> Option<Vec<i128>> {
        let n = graph.anchors.len();
        let mut d = vec![i128::MIN; n];
        d[graph.origin] = 0;
        for round in 0..=n {
            let mut changed = false;
            for e in &graph.edges {
                if d[e.from] != i128::MIN && d[e.from] + e.weight > d[e.to] {
                    d[e.to] = d[e.from] + e.weight;
                    changed = true;
                }
            }
            if !changed {
                return Some(d);
            }
            if round == n {
                return None;
            }
        }
        None
    }

    /// Every simple cycle as (edge count, weight), by brute force.
    fn simple_cycles(graph: &Graph) -> Vec<(usize, i128)> {
        fn walk(
            g: &Graph,
            start: usize,
            v: usize,
            seen: &mut Vec<usize>,
            w: i128,
            out: &mut Vec<(usize, i128)>,
        ) {
            for e in g.edges.iter().filter(|e| e.from == v) {
                if e.to == start {
                    out.push((seen.len(), w + e.weight));
                } else if e.to > start && !seen.contains(&e.to) {
                    seen.push(e.to);
                    walk(g, start, e.to, seen, w + e.weight, out);
                    seen.pop();
                }
            }
        }
        let mut out = Vec::new();
        for s in 0..graph.anchors.len() {
            walk(graph, s, s, &mut vec![s], 0, &mut out);
        }
        out
    }

    fn edges() -> impl Strategy<Value = Vec<(usize, usize, i128, u8)>> {
        prop::collection::vec(
            (0..ANCHORS.len(), 0..ANCHORS.len(), -6i128..6, 0u8..5),
            0..14,
        )
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        /// `spec/03` §6: the result cannot depend on the order constraints come in.
        #[test]
        fn order_does_not_matter(list in edges().prop_shuffle(), seed in any::<u64>()) {
            let a = Graph::new(&anchors(), &raw(&list)).unwrap();
            let mut shuffled = raw(&list);
            let mut s = seed;
            for i in (1..shuffled.len()).rev() {
                s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                shuffled.swap(i, usize::try_from(s >> 33).unwrap() % (i + 1));
            }
            let mut names = anchors();
            names.reverse();
            let b = Graph::new(&names, &shuffled).unwrap();
            prop_assert_eq!(&a.edges, &b.edges);
            prop_assert_eq!(least(&a, None), least(&b, None));
            prop_assert_eq!(smallest_positive(&a, None), smallest_positive(&b, None));
        }

        /// The least solution is the longest path; the cycle is §7.3's.
        #[test]
        fn against_brute_force(list in edges()) {
            let g = Graph::new(&anchors(), &raw(&list)).unwrap();
            let solved = least(&g, None);
            prop_assert_eq!(&solved, &reference(&g));
            let cycles = simple_cycles(&g);
            let positive: Vec<_> = cycles.iter().filter(|c| c.1 > 0).collect();
            let found = smallest_positive(&g, None);
            for hint in 1..=ANCHORS.len() {
                prop_assert_eq!(&smallest_positive(&g, Some(hint)), &found);
            }
            prop_assert_eq!(found.is_some(), solved.is_none());
            if let Some(cycle) = found {
                let k = positive.iter().map(|c| c.0).min().unwrap();
                let best = positive.iter().filter(|c| c.0 == k).map(|c| c.1).max().unwrap();
                let w: i128 = cycle.iter().map(|&i| g.edges[i].weight).sum();
                prop_assert_eq!((cycle.len(), w), (k, best));
                for (i, &e) in cycle.iter().enumerate() {
                    prop_assert_eq!(g.edges[e].to, g.edges[cycle[(i + 1) % k]].from);
                }
                let start = g.edges[cycle[0]].from;
                prop_assert!(cycle.iter().all(|&e| g.edges[e].from >= start));
            }
        }

        /// A warm start from below gives the same least solution.
        #[test]
        fn warm_start(list in edges(), more in edges()) {
            let before = Graph::new(&anchors(), &raw(&list)).unwrap();
            let mut all = list.clone();
            all.extend(more);
            let after = Graph::new(&anchors(), &raw(&all)).unwrap();
            if let Some(start) = least(&before, None) {
                prop_assert_eq!(least(&after, Some(&start)), least(&after, None));
            }
        }
    }
}
