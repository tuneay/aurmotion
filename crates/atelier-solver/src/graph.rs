//! The constraint graph (`spec/03` §2, §3, §6 step 2, §7.2): one vertex per anchor, one edge
//! per `to ≥ from + weight`, labelled with every rule that gives it.

use std::collections::BTreeMap;

use atelier_doc::text::{AnchorParts, anchor_parts};
use atelier_doc::time::{ticks, ticks_per_ms};
use atelier_doc::{
    Arrange, Code, Constraint, Document, Id, Issue, Node, Role, Snap, Tempo, Time, Timing, Token,
};

use crate::primitive;

/// The vertex every value is measured from: R1, `film.start = 0`. It is the source of the
/// longest paths, so R1 needs no edge.
pub(crate) const ORIGIN: &str = "film.start";

/// Which way an edge points relative to the rule as written (`b = a + c` or `b ≥ a + c`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Dir {
    /// `b ≥ a + c`: a lower bound on b.
    Forward,
    /// `a ≥ b − c`: the other half of an equality, an upper bound on b.
    Backward,
}

/// What gave an edge (`spec/03` §7.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Rule {
    /// An explicit `order`, `offset`, `pin`, or a `snap`'s equality.
    Constraint(Id),
    /// R4 (`fill`) or R5 (`fixed`).
    Timing(Id),
    /// R6.
    Sequence { parent: Id, child: Id },
    /// R8.
    MotionDuration { node: Id, motion: Id },
    /// R9.
    MotionRole { node: Id, motion: Id },
    /// R10.
    Reading(Id),
    /// R11.
    Primitive { node: Id, rule: &'static str },
    /// R3 (`motion: None`) and R7.
    Containment { node: Id, motion: Option<Id> },
    /// R2.
    Span(Id),
    /// S3: a written position's lower bound (`spec/03` §10.3); `axis` is `x` or `y`.
    Position { node: Id, axis: &'static str },
    /// S2: a canvas line (`spec/03` §10.3).
    Canvas(&'static str),
}

impl Rule {
    /// The priority of `spec/03` §7.2; 10 (`root`) is never an edge. A spatial graph has its
    /// own table (`spec/03` §10.6): constraint 1, position 2, canvas 3; the two kinds of graph
    /// never share an edge, so only the order within each matters.
    pub(crate) fn priority(&self) -> u8 {
        match self {
            Rule::Constraint(_) => 1,
            Rule::Timing(_) | Rule::Position { .. } => 2,
            Rule::Sequence { .. } | Rule::Canvas(_) => 3,
            Rule::MotionDuration { .. } => 4,
            Rule::MotionRole { .. } => 5,
            Rule::Reading(_) => 6,
            Rule::Primitive { .. } => 7,
            Rule::Containment { .. } => 8,
            Rule::Span(_) => 9,
        }
    }

    pub(crate) fn label(&self) -> String {
        match self {
            Rule::Constraint(id) => format!("constraint:{id}"),
            Rule::Timing(n) => format!("timing:{n}"),
            Rule::Sequence { parent, child } => format!("sequence:{parent}:{child}"),
            Rule::MotionDuration { node, motion } => format!("motion_duration:{node}.{motion}"),
            Rule::MotionRole { node, motion } => format!("motion_role:{node}.{motion}"),
            Rule::Reading(n) => format!("reading:{n}"),
            Rule::Primitive { node, rule } => format!("primitive:{node}:{rule}"),
            Rule::Containment { node, motion: None } => format!("containment:{node}"),
            Rule::Containment {
                node,
                motion: Some(m),
            } => format!("containment:{node}.{m}"),
            Rule::Span(n) => format!("span:{n}"),
            Rule::Position { node, axis } => format!("position:{node}.{axis}"),
            Rule::Canvas(line) => format!("canvas:{line}"),
        }
    }
}

/// One source of an edge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Source {
    pub(crate) label: String,
    pub(crate) rule: Rule,
    pub(crate) dir: Dir,
}

impl Source {
    fn key(&self) -> (u8, &[u8]) {
        (self.rule.priority(), self.label.as_bytes())
    }
}

/// `to ≥ from + weight`, before merging.
#[derive(Clone, Debug)]
pub(crate) struct RawEdge {
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) weight: i128,
    pub(crate) rule: Rule,
    pub(crate) dir: Dir,
}

/// A merged edge: the tightest bound between two anchors and every source that gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Edge {
    pub(crate) from: usize,
    pub(crate) to: usize,
    pub(crate) weight: i128,
    /// By priority, then label bytes; never empty.
    pub(crate) sources: Vec<Source>,
}

/// Vertices in byte order; edges in `(priority, label, from, to)` order (`spec/03` §7.3).
#[derive(Clone, Debug)]
pub(crate) struct Graph {
    pub(crate) anchors: Vec<String>,
    pub(crate) edges: Vec<Edge>,
    pub(crate) origin: usize,
}

impl Graph {
    /// Merges raw edges over `anchors`, measured from `film.start`. Every endpoint must be one
    /// of `anchors`.
    pub(crate) fn new(anchors: &[String], raw: &[RawEdge]) -> Result<Graph, Issue> {
        Graph::rooted(anchors, raw, ORIGIN)
    }

    /// Merges raw edges over `anchors`, measured from `origin`.
    pub(crate) fn rooted(
        anchors: &[String],
        raw: &[RawEdge],
        origin: &str,
    ) -> Result<Graph, Issue> {
        let mut sorted = anchors.to_vec();
        sorted.sort();
        sorted.dedup();
        let index: BTreeMap<&str, usize> = sorted
            .iter()
            .enumerate()
            .map(|(i, a)| (a.as_str(), i))
            .collect();
        let find = |a: &str| {
            index.get(a).copied().ok_or_else(|| {
                Issue::new(
                    Code::DanglingReference,
                    "",
                    format!("anchor `{a}` points at nothing"),
                )
            })
        };
        let mut merged: BTreeMap<(usize, usize), (i128, Vec<Source>)> = BTreeMap::new();
        for e in raw {
            let key = (find(&e.from)?, find(&e.to)?);
            let source = Source {
                label: e.rule.label(),
                rule: e.rule.clone(),
                dir: e.dir,
            };
            match merged.get_mut(&key) {
                Some((w, sources)) if *w == e.weight => sources.push(source),
                Some((w, _)) if *w > e.weight => {}
                _ => {
                    merged.insert(key, (e.weight, vec![source]));
                }
            }
        }
        let mut edges: Vec<Edge> = merged
            .into_iter()
            .map(|((from, to), (weight, mut sources))| {
                sources.sort_by(|a, b| a.key().cmp(&b.key()));
                sources.dedup_by(|a, b| a.label == b.label);
                Edge {
                    from,
                    to,
                    weight,
                    sources,
                }
            })
            .collect();
        edges.sort_by(|a, b| {
            (a.sources[0].key(), a.from, a.to).cmp(&(b.sources[0].key(), b.from, b.to))
        });
        let origin = find(origin)?;
        Ok(Graph {
            anchors: sorted,
            edges,
            origin,
        })
    }

    pub(crate) fn index(&self, anchor: &str) -> Option<usize> {
        self.anchors
            .binary_search_by(|a| a.as_str().cmp(anchor))
            .ok()
    }
}

/// Everything step 2 of `spec/03` §6 reads from a document.
pub(crate) struct Model<'a> {
    pub(crate) doc: &'a Document,
    pub(crate) tempo: Option<&'a Tempo>,
    pub(crate) tpm: i128,
    pub(crate) anchors: Vec<String>,
    /// Every implicit and explicit edge but the snaps'.
    pub(crate) raw: Vec<RawEdge>,
    /// The `snap` constraints, by id.
    pub(crate) snaps: Vec<(&'a Id, &'a Snap)>,
}

/// `b = a + c` as two edges.
pub(crate) fn equal(out: &mut Vec<RawEdge>, a: &str, b: &str, c: i128, rule: &Rule) {
    out.push(RawEdge {
        from: a.into(),
        to: b.into(),
        weight: c,
        rule: rule.clone(),
        dir: Dir::Forward,
    });
    out.push(RawEdge {
        from: b.into(),
        to: a.into(),
        weight: -c,
        rule: rule.clone(),
        dir: Dir::Backward,
    });
}

/// `b ≥ a + c`.
pub(crate) fn at_least(out: &mut Vec<RawEdge>, a: &str, b: &str, c: i128, rule: Rule) {
    out.push(RawEdge {
        from: a.into(),
        to: b.into(),
        weight: c,
        rule,
        dir: Dir::Forward,
    });
}

impl<'a> Model<'a> {
    /// Builds the graph's material from a document that passed validation. An invalid
    /// document is reported, never a panic.
    pub(crate) fn new(doc: &'a Document) -> Result<Model<'a>, Issue> {
        let tempo = match doc.nodes.get("film") {
            Some(Node::Film(film)) => film.tempo.as_ref(),
            _ => return Err(Issue::new(Code::Root, "nodes", "there is no `film` node")),
        };
        let mut model = Model {
            doc,
            tempo,
            tpm: ticks_per_ms(tempo),
            anchors: Vec::new(),
            raw: Vec::new(),
            snaps: Vec::new(),
        };
        let mut children: BTreeMap<&str, Vec<(&str, &Id)>> = BTreeMap::new();
        for (id, node) in &doc.nodes {
            if let (Some(parent), Some(order)) = (node.parent(), node.order()) {
                children
                    .entry(parent.as_str())
                    .or_default()
                    .push((order.as_str(), id));
            }
        }
        for list in children.values_mut() {
            list.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
        }
        for (id, node) in &doc.nodes {
            model.node(
                id,
                node,
                children.get(id.as_str()).map_or(&[], Vec::as_slice),
            )?;
        }
        for (id, constraint) in &doc.constraints {
            model.constraint(id, constraint)?;
        }
        Ok(model)
    }

    pub(crate) fn ticks(&self, time: &Time, path: &str) -> Result<i128, Issue> {
        ticks(time, self.tempo).ok_or_else(|| {
            Issue::new(
                Code::TempoMissing,
                path,
                "a beat duration needs a tempo and a known divisor",
            )
        })
    }

    fn node(&mut self, id: &Id, node: &Node, children: &[(&str, &Id)]) -> Result<(), Issue> {
        let (start, end) = (format!("{id}.start"), format!("{id}.end"));
        self.anchors.push(start.clone());
        self.anchors.push(end.clone());
        at_least(&mut self.raw, &start, &end, 0, Rule::Span(id.clone()));
        if let Some(parent) = node.parent() {
            let rule = Rule::Containment {
                node: id.clone(),
                motion: None,
            };
            at_least(
                &mut self.raw,
                &format!("{parent}.start"),
                &start,
                0,
                rule.clone(),
            );
            at_least(&mut self.raw, &end, &format!("{parent}.end"), 0, rule);
        }
        match node.timing() {
            Timing::Hug => {}
            Timing::Fill => {
                if let Some(parent) = node.parent() {
                    let rule = Rule::Timing(id.clone());
                    equal(&mut self.raw, &format!("{parent}.end"), &end, 0, &rule);
                }
            }
            Timing::Fixed(fixed) => {
                let d = self.ticks(&fixed.duration, &format!("nodes/{id}/timing/duration"))?;
                equal(&mut self.raw, &start, &end, d, &Rule::Timing(id.clone()));
            }
        }
        if node.arrange() == Some(Arrange::Sequence) {
            self.sequence(id, &start, children)?;
        }
        if let Node::Layer(layer) = node {
            for (m, motion) in &layer.motions {
                let (ms, me) = (format!("{id}.{m}.start"), format!("{id}.{m}.end"));
                self.anchors.push(ms.clone());
                self.anchors.push(me.clone());
                let contain = Rule::Containment {
                    node: id.clone(),
                    motion: Some(m.clone()),
                };
                at_least(&mut self.raw, &start, &ms, 0, contain.clone());
                at_least(&mut self.raw, &me, &end, 0, contain);
                let path = format!("nodes/{id}/motions/{m}");
                let d = match (self.doc.tokens.get(&motion.curve), &motion.duration) {
                    (Some(Token::Spring(s)), _) => i128::from(s.duration_ms) * self.tpm,
                    (Some(_), Some(time)) => self.ticks(time, &format!("{path}/duration"))?,
                    _ => {
                        return Err(Issue::new(
                            Code::DurationRule,
                            path,
                            "the motion has no duration",
                        ));
                    }
                };
                let duration = Rule::MotionDuration {
                    node: id.clone(),
                    motion: m.clone(),
                };
                equal(&mut self.raw, &ms, &me, d, &duration);
                let role = Rule::MotionRole {
                    node: id.clone(),
                    motion: m.clone(),
                };
                match motion.role {
                    Role::Enter => equal(&mut self.raw, &start, &ms, 0, &role),
                    Role::Exit => equal(&mut self.raw, &me, &end, 0, &role),
                    Role::Standard => {}
                }
            }
            primitive::rules(self, id, layer)?;
        }
        Ok(())
    }

    fn sequence(&mut self, id: &Id, start: &str, children: &[(&str, &Id)]) -> Result<(), Issue> {
        let mut previous: Option<&Id> = None;
        for &(_, child) in children {
            let rule = Rule::Sequence {
                parent: id.clone(),
                child: child.clone(),
            };
            let child_start = format!("{child}.start");
            match previous {
                None => equal(&mut self.raw, start, &child_start, 0, &rule),
                Some(prev) => {
                    let overlap = match self.doc.nodes.get(child) {
                        Some(Node::Scene(scene)) => match &scene.transition_in {
                            Some(t) => self.ticks(
                                &t.overlap,
                                &format!("nodes/{child}/transition_in/overlap"),
                            )?,
                            None => 0,
                        },
                        _ => 0,
                    };
                    equal(
                        &mut self.raw,
                        &format!("{prev}.end"),
                        &child_start,
                        -overlap,
                        &rule,
                    );
                }
            }
            previous = Some(child);
        }
        Ok(())
    }

    fn constraint(&mut self, id: &'a Id, constraint: &'a Constraint) -> Result<(), Issue> {
        let p = format!("constraints/{id}");
        let rule = Rule::Constraint(id.clone());
        match constraint {
            Constraint::Order(c) => {
                let gap = self.ticks(&c.min_gap, &format!("{p}/min_gap"))?;
                at_least(&mut self.raw, c.from.as_str(), c.to.as_str(), gap, rule);
            }
            Constraint::Offset(c) => {
                let delta = self.ticks(&c.delta, &format!("{p}/delta"))?;
                equal(&mut self.raw, c.from.as_str(), c.to.as_str(), delta, &rule);
            }
            Constraint::Pin(c) => {
                let at = i128::from(c.at_ms) * self.tpm;
                equal(&mut self.raw, ORIGIN, c.anchor.as_str(), at, &rule);
            }
            Constraint::Snap(c) => {
                if self.tempo.is_none() {
                    return Err(Issue::new(Code::TempoMissing, p, "`snap` needs a tempo"));
                }
                self.ticks(&c.shift, &format!("{p}/shift"))?;
                self.snaps.push((id, c));
            }
            // Space has its own graphs (`crate::space`).
            Constraint::Align(_) | Constraint::Gap(_) => {}
        }
        Ok(())
    }

    /// The graph of every edge but the snaps', plus `extra`.
    pub(crate) fn graph(&self, extra: &[RawEdge]) -> Result<Graph, Issue> {
        if extra.is_empty() {
            return Graph::new(&self.anchors, &self.raw);
        }
        let mut raw = self.raw.clone();
        raw.extend_from_slice(extra);
        Graph::new(&self.anchors, &raw)
    }
}

/// The node an anchor belongs to.
pub(crate) fn anchor_node(anchor: &str) -> Option<&str> {
    match anchor_parts(anchor)? {
        AnchorParts::Node { node, .. } | AnchorParts::Motion { node, .. } => Some(node),
    }
}
