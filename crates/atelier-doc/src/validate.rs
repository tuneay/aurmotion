//! Structural validation (`spec/02` §11). Every rule runs and every finding is kept; the
//! caller sorts them ([`crate::Issues::collect`]).
//!
//! The rules that need a primitive's contract (`unknown_primitive`, `unknown_slot`,
//! `prop_schema`, `reading_window`) belong to A1.4 and are behind
//! [`crate::PrimitiveContracts`]. Solvability is A1.3's (`spec/03` §6).

use std::collections::{BTreeMap, BTreeSet};

use crate::error::{Code, Issue};
use crate::model::{
    Arrange, Asset, AssetKind, Bond, Camera, CameraKeyframe, CameraProperty, Constraint, Document,
    Film, Keyframe, KeyframeValue, Layer, Motion, Node, PropValue, Role, Tempo, Time, Timing,
    Token,
};
use crate::scalar::{Anchor, Id, Order, SpaceAnchor, TokenId};
use crate::text::{AnchorParts, SpaceAnchorParts};
use crate::time::{self, DIVISORS};

/// The structural findings for `doc`, unordered.
#[must_use]
pub fn validate(doc: &Document) -> Vec<Issue> {
    let tempo = match doc.nodes.get("film") {
        Some(Node::Film(film)) => film.tempo.as_ref(),
        _ => None,
    };
    let mut v = Validator {
        doc,
        tempo,
        issues: Vec::new(),
    };
    v.tree();
    for (id, node) in &doc.nodes {
        v.node(id, node);
    }
    for (id, constraint) in &doc.constraints {
        v.constraint(id, constraint);
    }
    v.placement_roots();
    for (id, token) in &doc.tokens {
        v.token(id.as_str(), token);
    }
    v.issues
}

struct Validator<'a> {
    doc: &'a Document,
    tempo: Option<&'a Tempo>,
    issues: Vec<Issue>,
}

const MAX_MS: i64 = 3_600_000;
/// The largest |px| of a spatial difference or position (`spec/03` §10.4–§10.5), and of the
/// camera's framing (`spec/02` §1.1).
const MAX_PX: i64 = 65_536;
/// The camera's zoom, thousandths: from a thousandth of the design plane to a thousand times.
const ZOOM_MILLI: (i64, i64) = (1, 1_000_000);
/// A layer's depth behind the design plane, thousandths of the camera's distance at rest.
const DEPTH_MILLI: (i64, i64) = (0, 1_000_000);

impl<'a> Validator<'a> {
    fn push(&mut self, code: Code, path: impl Into<String>, detail: impl Into<String>) {
        self.issues.push(Issue::new(code, path, detail));
    }

    fn range(&mut self, path: &str, what: &str, value: i64, lo: i64, hi: i64) {
        if !(lo..=hi).contains(&value) {
            self.push(
                Code::Range,
                path,
                format!("{what} is {value}; {lo}–{hi} allowed"),
            );
        }
    }

    // ---- tree: root, parents, cycles, kinds, orders, positions ----

    fn tree(&mut self) {
        self.root();
        self.parents();
        let children = self.siblings();
        self.placement(&children);
    }

    fn root(&mut self) {
        let nodes = &self.doc.nodes;
        match nodes.get("film") {
            None => self.push(Code::Root, "nodes", "there is no `film` node"),
            Some(Node::Film(_)) => {}
            Some(other) => self.push(
                Code::Root,
                "nodes/film",
                format!("the root must be a film node, not a {}", other.kind()),
            ),
        }
        for (id, node) in nodes {
            if matches!(node, Node::Film(_)) && id.as_str() != "film" {
                self.push(
                    Code::Root,
                    format!("nodes/{id}"),
                    "only the root may be a film node",
                );
            }
        }
    }

    fn parents(&mut self) {
        let nodes = &self.doc.nodes;
        for (id, node) in nodes {
            let Some(parent) = node.parent() else {
                continue;
            };
            let path = format!("nodes/{id}/parent");
            let Some(parent_node) = nodes.get(parent) else {
                self.push(Code::DanglingReference, path, format!("no node `{parent}`"));
                continue;
            };
            match self.ancestors(id) {
                Chain::Cycle => {
                    self.push(Code::TreeCycle, path, "the parent chain loops");
                    continue;
                }
                Chain::Broken => continue,
                Chain::Root(ancestors) => {
                    if matches!(node, Node::Scene(_))
                        && ancestors
                            .iter()
                            .any(|a| matches!(nodes.get(*a), Some(Node::Scene(_))))
                    {
                        self.push(
                            Code::KindParent,
                            path.clone(),
                            "a scene cannot sit inside a scene",
                        );
                    }
                }
            }
            if matches!(parent_node, Node::Layer(_)) {
                self.push(
                    Code::KindParent,
                    path,
                    format!("layer `{parent}` cannot have children"),
                );
            }
        }
    }

    /// Each parent's children in sibling order; reports duplicate orders.
    fn siblings(&mut self) -> Children<'a> {
        let doc: &'a Document = self.doc;
        let nodes = &doc.nodes;
        let mut children: Children<'a> = BTreeMap::new();
        for (id, node) in nodes {
            if let (Some(parent), Some(order)) = (node.parent(), node.order()) {
                children.entry(parent).or_default().push((order, id));
            }
        }
        for siblings in children.values_mut() {
            siblings.sort();
            for pair in siblings.windows(2) {
                if pair[0].0 == pair[1].0 {
                    let (order, id) = pair[1];
                    self.push(
                        Code::DuplicateOrder,
                        format!("nodes/{id}/order"),
                        format!("order `{order}` is also used by sibling `{}`", pair[0].1),
                    );
                }
            }
        }
        children
    }

    /// `fill` and `transition_in`, which depend on the parent and the position.
    fn placement(&mut self, children: &Children<'a>) {
        let nodes = &self.doc.nodes;
        if let Some(Node::Film(film)) = nodes.get("film")
            && film.timing == Timing::Fill
        {
            self.push(
                Code::FillNotAllowed,
                "nodes/film/timing",
                "the root cannot `fill`",
            );
        }
        for (id, node) in nodes {
            let Some(parent) = node.parent().and_then(|p| nodes.get(p)) else {
                continue;
            };
            let in_sequence = parent.arrange() == Some(Arrange::Sequence);
            if in_sequence && *node.timing() == Timing::Fill {
                self.push(
                    Code::FillNotAllowed,
                    format!("nodes/{id}/timing"),
                    "a child of a `sequence` cannot `fill`",
                );
            }
            if let Node::Scene(scene) = node
                && scene.transition_in.is_some()
            {
                let first = node
                    .parent()
                    .and_then(|p| children.get(p))
                    .and_then(|s| s.first());
                let is_first = first.is_some_and(|(_, first)| *first == id);
                if !in_sequence || is_first {
                    self.push(
                        Code::TransitionPosition,
                        format!("nodes/{id}/transition_in"),
                        "only a non-first child of a `sequence` parent has a transition in",
                    );
                }
            }
        }
    }

    /// The ancestors of `id`, nearest first, if the chain reaches the root.
    fn ancestors(&self, id: &Id) -> Chain<'a> {
        let nodes = &self.doc.nodes;
        let mut seen = BTreeSet::new();
        let mut out = Vec::new();
        let mut current = id;
        loop {
            if !seen.insert(current) {
                return Chain::Cycle;
            }
            let Some(node) = nodes.get(current) else {
                return Chain::Broken;
            };
            let Some(parent) = node.parent() else {
                return if current.as_str() == "film" {
                    Chain::Root(out)
                } else {
                    Chain::Broken
                };
            };
            let Some((parent, _)) = nodes.get_key_value(parent) else {
                return Chain::Broken;
            };
            out.push(parent);
            current = parent;
        }
    }

    fn is_descendant(&self, node: &Id, of: &Id) -> bool {
        match self.ancestors(node) {
            Chain::Root(ancestors) => ancestors.contains(&of),
            _ => false,
        }
    }

    // ---- nodes ----

    fn node(&mut self, id: &Id, node: &Node) {
        let base = format!("nodes/{id}");
        self.timing(&format!("{base}/timing"), node.timing());
        match node {
            Node::Film(film) => self.film(film),
            Node::Scene(scene) => {
                if let Some(asset) = &scene.ui_source
                    && !self.doc.assets.contains_key(asset)
                {
                    self.push(
                        Code::DanglingReference,
                        format!("{base}/ui_source"),
                        format!("no asset `{asset}`"),
                    );
                }
                if let Some(t) = &scene.transition_in {
                    let tp = format!("{base}/transition_in");
                    self.time(&format!("{tp}/overlap"), &t.overlap, true);
                    match (t.bond, &t.via) {
                        (Bond::NoBond, Some(_)) => {
                            self.push(
                                Code::ViaScope,
                                format!("{tp}/via"),
                                "bond `none` has no `via`",
                            );
                        }
                        (Bond::NoBond, None) => {}
                        (_, None) => self.push(Code::ViaScope, tp, "a bond needs a `via` element"),
                        (_, Some(via)) => {
                            if !self.doc.nodes.contains_key(via) {
                                self.push(
                                    Code::DanglingReference,
                                    format!("{tp}/via"),
                                    format!("no node `{via}`"),
                                );
                            } else if !self.is_descendant(via, id) {
                                self.push(
                                    Code::ViaScope,
                                    format!("{tp}/via"),
                                    format!("`{via}` is not a descendant of scene `{id}`"),
                                );
                            }
                        }
                    }
                }
            }
            Node::Group(_) => {}
            Node::Layer(layer) => self.layer(&base, layer),
        }
    }

    fn film(&mut self, film: &Film) {
        let p = "nodes/film";
        self.range(
            &format!("{p}/canvas"),
            "width_px",
            film.canvas.width_px,
            16,
            16_384,
        );
        self.range(
            &format!("{p}/canvas"),
            "height_px",
            film.canvas.height_px,
            16,
            16_384,
        );
        let (num, den) = (film.fps.num, film.fps.den);
        let fps_ok = (den == 1 || den == 1001) && num <= 240_000 && num >= den && num <= 240 * den;
        if !fps_ok {
            self.push(
                Code::Range,
                format!("{p}/fps"),
                format!("{num}/{den} fps is outside the allowed rates"),
            );
        }
        match self.doc.tokens.get(film.background.as_str()) {
            Some(Token::Color(_)) => {}
            Some(_) => self.push(
                Code::DanglingReference,
                format!("{p}/background"),
                "the background must be a color token",
            ),
            None => self.push(
                Code::DanglingReference,
                format!("{p}/background"),
                format!("no token `{}`", film.background),
            ),
        }
        if let Some(t) = &film.tempo {
            let tp = format!("{p}/tempo");
            self.range(&tp, "bpm_milli", t.bpm_milli, 20_000, 400_000);
            self.range(&tp, "origin_ms", t.origin_ms, -MAX_MS, MAX_MS);
            self.range(&tp, "beats_per_bar", t.beats_per_bar, 1, 16);
        }
        if let Some(shutter) = &film.shutter {
            let sp = format!("{p}/shutter");
            self.range(&sp, "angle_mdeg", shutter.angle_mdeg, 1, 360_000);
        }
        if let Some(grain) = &film.grain {
            let gp = format!("{p}/grain");
            self.range(&gp, "sigma_milli", grain.sigma_milli, 1, 3_800);
            self.range(&gp, "seed", grain.seed, 0, i64::from(u32::MAX));
        }
        if let Some(camera) = &film.camera {
            for (name, keyframe) in &camera.keyframes {
                self.camera_keyframe(&format!("{p}/camera/keyframes/{name}"), keyframe, camera);
            }
        }
    }

    /// A camera keyframe (`spec/02` §1.1): a layer keyframe's rules on the camera's own
    /// properties, `x` and `y` in px, `zoom` in thousandths.
    fn camera_keyframe(&mut self, kp: &str, keyframe: &CameraKeyframe, camera: &Camera) {
        self.anchor(&format!("{kp}/at"), &keyframe.at.anchor);
        self.time(&format!("{kp}/at"), &keyframe.at.offset, false);
        let vp = format!("{kp}/value");
        match (keyframe.property, &keyframe.value) {
            (CameraProperty::X | CameraProperty::Y, KeyframeValue::Px(n)) => {
                self.range(&vp, "px", *n, -MAX_PX, MAX_PX);
            }
            (CameraProperty::Zoom, KeyframeValue::Milli(n)) => {
                self.range(&vp, "milli", *n, ZOOM_MILLI.0, ZOOM_MILLI.1);
            }
            (property, _) => self.push(
                Code::WrongType,
                vp,
                match property {
                    CameraProperty::Zoom => "the camera's `zoom` is a `milli` value",
                    CameraProperty::X | CameraProperty::Y => {
                        "the camera's `x` and `y` are `px` values"
                    }
                },
            ),
        }
        if let Some(from) = &keyframe.from {
            let same = camera
                .keyframes
                .get(from)
                .is_some_and(|k| k.property == keyframe.property);
            if !same {
                self.push(
                    Code::DanglingReference,
                    format!("{kp}/from"),
                    format!(
                        "no keyframe `{from}` of `{}` on the camera",
                        keyframe.property.as_str()
                    ),
                );
            }
        }
        self.segment(kp, keyframe.from.as_ref(), keyframe.curve.as_ref());
    }

    fn layer(&mut self, base: &str, layer: &Layer) {
        for (name, value) in &layer.props {
            self.prop(&format!("{base}/props/{name}"), value);
        }
        let mut seen_role: BTreeMap<&str, &Id> = BTreeMap::new();
        for (name, motion) in &layer.motions {
            let mp = format!("{base}/motions/{name}");
            if matches!(name.as_str(), "start" | "end") {
                self.push(
                    Code::SyntaxId,
                    mp.clone(),
                    "`start` and `end` are a node's own anchors",
                );
            }
            let role = match motion.role {
                Role::Enter => Some("enter"),
                Role::Exit => Some("exit"),
                Role::Standard => None,
            };
            if let Some(role) = role {
                if let Some(first) = seen_role.get(role) {
                    self.push(
                        Code::RoleDuplicate,
                        mp.clone(),
                        format!("`{first}` is already the {role}"),
                    );
                } else {
                    seen_role.insert(role, name);
                }
            }
            self.motion(&mp, motion);
        }
        for (name, keyframe) in &layer.keyframes {
            self.keyframe(&format!("{base}/keyframes/{name}"), keyframe, layer);
        }
        if let Some(depth) = layer.depth_milli {
            self.range(
                &format!("{base}/depth_milli"),
                "depth_milli",
                depth,
                DEPTH_MILLI.0,
                DEPTH_MILLI.1,
            );
        }
    }

    fn motion(&mut self, mp: &str, motion: &Motion) {
        for (name, value) in &motion.props {
            self.prop(&format!("{mp}/props/{name}"), value);
        }
        if let Some(d) = &motion.duration {
            self.time(&format!("{mp}/duration"), d, false);
        }
        let token = match self.doc.tokens.get(motion.curve.as_str()) {
            Some(t) if t.is_motion_curve() => t,
            Some(_) => {
                self.push(
                    Code::DanglingReference,
                    format!("{mp}/curve"),
                    "a motion curve must be a spring, bezier, exp_in or linear token",
                );
                return;
            }
            None => {
                self.push(
                    Code::DanglingReference,
                    format!("{mp}/curve"),
                    format!("no token `{}`", motion.curve),
                );
                return;
            }
        };
        match (token, &motion.duration) {
            (Token::Spring(_), Some(_)) => {
                self.push(
                    Code::DurationRule,
                    format!("{mp}/duration"),
                    "a spring's duration is its T",
                );
            }
            (Token::Spring(_), None) => {}
            (_, None) => self.push(
                Code::DurationRule,
                mp,
                "a non-spring motion needs a duration",
            ),
            (token, Some(d)) => {
                let (Some((min, max)), Some(ticks)) =
                    (token.duration_range(), time::ticks(d, self.tempo))
                else {
                    return;
                };
                let per_ms = time::ticks_per_ms(self.tempo);
                if ticks < i128::from(min) * per_ms || ticks > i128::from(max) * per_ms {
                    self.push(
                        Code::DurationRange,
                        format!("{mp}/duration"),
                        format!("`{}` allows {min}–{max} ms", motion.curve),
                    );
                }
            }
        }
    }

    fn keyframe(&mut self, kp: &str, keyframe: &Keyframe, layer: &Layer) {
        self.anchor(&format!("{kp}/at"), &keyframe.at.anchor);
        self.time(&format!("{kp}/at"), &keyframe.at.offset, false);
        if let KeyframeValue::Token(t) = &keyframe.value
            && !matches!(self.doc.tokens.get(t.as_str()), Some(Token::Color(_)))
        {
            self.push(
                Code::DanglingReference,
                format!("{kp}/value"),
                format!("`{t}` is not a color token"),
            );
        }
        if let Some(from) = &keyframe.from {
            let same = layer
                .keyframes
                .get(from)
                .is_some_and(|k| k.property == keyframe.property);
            if !same {
                self.push(
                    Code::DanglingReference,
                    format!("{kp}/from"),
                    format!(
                        "no keyframe `{from}` of `{}` on this layer",
                        keyframe.property
                    ),
                );
            }
        }
        self.segment(kp, keyframe.from.as_ref(), keyframe.curve.as_ref());
    }

    /// A keyframe's travel from `from` on `curve` (`spec/02` §6): the two come together, and the
    /// curve is a bezier, `exp_in` or linear token.
    fn segment(&mut self, kp: &str, from: Option<&Id>, curve: Option<&TokenId>) {
        match (from, curve) {
            (Some(_), None) | (None, Some(_)) => {
                self.push(Code::KeyframeCurve, kp, "`from` and `curve` come together");
            }
            _ => {}
        }
        if let Some(curve) = curve {
            match self.doc.tokens.get(curve.as_str()) {
                Some(Token::Spring(_)) => self.push(
                    Code::KeyframeCurve,
                    format!("{kp}/curve"),
                    "a spring cannot fit between two keyframes",
                ),
                Some(Token::Bezier(_) | Token::ExpIn(_) | Token::Linear(_)) => {}
                Some(_) => self.push(
                    Code::DanglingReference,
                    format!("{kp}/curve"),
                    "a keyframe curve must be a bezier, exp_in or linear token",
                ),
                None => self.push(
                    Code::DanglingReference,
                    format!("{kp}/curve"),
                    format!("no token `{curve}`"),
                ),
            }
        }
    }

    // ---- values ----

    fn timing(&mut self, path: &str, timing: &Timing) {
        if let Timing::Fixed(fixed) = timing {
            self.time(&format!("{path}/duration"), &fixed.duration, true);
        }
    }

    fn time(&mut self, path: &str, time: &Time, non_negative: bool) {
        match *time {
            Time::Ms(ms) => self.range(
                path,
                "ms",
                ms.ms,
                if non_negative { 0 } else { -MAX_MS },
                MAX_MS,
            ),
            Time::Beats(b) => {
                self.range(
                    path,
                    "beats",
                    b.beats,
                    if non_negative { 0 } else { -10_000 },
                    10_000,
                );
                if !DIVISORS.contains(&b.div) {
                    self.push(
                        Code::Range,
                        path,
                        format!("div is {}; one of {DIVISORS:?} allowed", b.div),
                    );
                }
                if self.tempo.is_none() {
                    self.push(Code::TempoMissing, path, "a beat duration needs a tempo");
                }
            }
        }
    }

    fn prop(&mut self, path: &str, value: &PropValue) {
        match value {
            PropValue::Time(t) => self.time(path, t, false),
            PropValue::Token(t) if !self.doc.tokens.contains_key(t.as_str()) => {
                self.push(Code::DanglingReference, path, format!("no token `{t}`"));
            }
            PropValue::Asset(a) if !self.doc.assets.contains_key(a) => {
                self.push(Code::DanglingReference, path, format!("no asset `{a}`"));
            }
            PropValue::Node(n) if !self.doc.nodes.contains_key(n) => {
                self.push(Code::DanglingReference, path, format!("no node `{n}`"));
            }
            PropValue::List(items) => {
                if items.len() > 256 {
                    self.push(
                        Code::Range,
                        path,
                        format!("{} elements; at most 256", items.len()),
                    );
                }
                for (i, item) in items.iter().enumerate() {
                    self.prop(&format!("{path}/list/{i}"), item);
                }
            }
            _ => {}
        }
    }

    fn anchor(&mut self, path: &str, anchor: &Anchor) {
        let found = match anchor.parts() {
            Some(AnchorParts::Node { node, .. }) => self.doc.nodes.contains_key(node),
            Some(AnchorParts::Motion { node, motion, .. }) => {
                matches!(self.doc.nodes.get(node), Some(Node::Layer(l)) if l.motions.contains_key(motion))
            }
            None => false,
        };
        if !found {
            self.push(
                Code::DanglingReference,
                path,
                format!("anchor `{anchor}` points at nothing"),
            );
        }
    }

    fn constraint(&mut self, id: &Id, constraint: &Constraint) {
        let p = format!("constraints/{id}");
        match constraint {
            Constraint::Order(c) => {
                self.anchor(&format!("{p}/from"), &c.from);
                self.anchor(&format!("{p}/to"), &c.to);
                self.time(&format!("{p}/min_gap"), &c.min_gap, false);
            }
            Constraint::Offset(c) => {
                self.anchor(&format!("{p}/from"), &c.from);
                self.anchor(&format!("{p}/to"), &c.to);
                self.time(&format!("{p}/delta"), &c.delta, false);
            }
            Constraint::Snap(c) => {
                self.anchor(&format!("{p}/anchor"), &c.anchor);
                self.time(&format!("{p}/shift"), &c.shift, false);
                if self.tempo.is_none() {
                    self.push(Code::TempoMissing, p, "`snap` needs a tempo");
                }
            }
            Constraint::Pin(c) => {
                self.anchor(&format!("{p}/anchor"), &c.anchor);
                self.range(&format!("{p}/at_ms"), "at_ms", c.at_ms, 0, MAX_MS);
            }
            Constraint::Align(c) => {
                let from = self.space_anchor(&format!("{p}/from"), &c.from);
                let to = self.space_anchor(&format!("{p}/to"), &c.to);
                self.range(
                    &format!("{p}/delta_px"),
                    "delta_px",
                    c.delta_px,
                    -MAX_PX,
                    MAX_PX,
                );
                if to.is_some_and(|t| !t.is_position()) {
                    self.push(
                        Code::SpacePlacement,
                        format!("{p}/to"),
                        "a canvas line is fixed; an `align` places a layer's position",
                    );
                }
                self.same_axis(&p, from, to);
            }
            Constraint::Gap(c) => {
                let from = self.space_anchor(&format!("{p}/from"), &c.from);
                let to = self.space_anchor(&format!("{p}/to"), &c.to);
                self.range(&format!("{p}/min_px"), "min_px", c.min_px, -MAX_PX, MAX_PX);
                self.same_axis(&p, from, to);
            }
        }
    }

    // ---- space (`spec/03` §10) ----

    /// The anchor's parts if it points at a canvas line of `film` or at a layer's `px`
    /// position; reports `dangling_reference` and `space_keyframed`.
    fn space_anchor<'s>(
        &mut self,
        path: &str,
        anchor: &'s SpaceAnchor,
    ) -> Option<SpaceAnchorParts<'s>> {
        let parts = anchor.parts()?;
        if !resolves(self.doc, parts) {
            self.push(
                Code::DanglingReference,
                path,
                format!("spatial anchor `{anchor}` points at nothing"),
            );
            return None;
        }
        let keyframed = match self.doc.nodes.get(parts.node) {
            Some(Node::Layer(l)) if parts.is_position() => l
                .keyframes
                .values()
                .any(|k| k.property.as_str() == parts.name),
            _ => false,
        };
        if keyframed {
            self.push(
                Code::SpaceKeyframed,
                path,
                format!(
                    "keyframes manage `{}`'s `{}`; the position comes from either keyframes or constraints",
                    parts.node, parts.name
                ),
            );
        }
        Some(parts)
    }

    fn same_axis(
        &mut self,
        path: &str,
        from: Option<SpaceAnchorParts<'_>>,
        to: Option<SpaceAnchorParts<'_>>,
    ) {
        if let (Some(from), Some(to)) = (from, to)
            && from.axis != to.axis
        {
            self.push(
                Code::SpaceAxis,
                path,
                format!(
                    "`{}.{}` and `{}.{}` are on different axes",
                    from.node, from.name, to.node, to.name
                ),
            );
        }
    }

    /// `space_placement`: every position must be reachable from its axis's root through the
    /// constraint graph (`spec/03` §10.5). Canvas lines and unplaced positions are roots;
    /// `align` connects both ways, `gap` forward. Structural: values do not matter.
    fn placement_roots(&mut self) {
        let doc: &'a Document = self.doc;
        let usable = |a: &'a SpaceAnchor| a.parts().filter(|p| resolves(doc, *p));
        let mut edges: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut placed: BTreeMap<&str, &Id> = BTreeMap::new();
        let mut positions: BTreeSet<&str> = BTreeSet::new();
        for (id, constraint) in &doc.constraints {
            let (from, to, align) = match constraint {
                Constraint::Align(c) => (&c.from, &c.to, true),
                Constraint::Gap(c) => (&c.from, &c.to, false),
                _ => continue,
            };
            match (usable(from), usable(to)) {
                (Some(f), Some(t)) if f.axis == t.axis => {}
                _ => continue,
            }
            for a in [from, to] {
                if a.parts().is_some_and(|p| p.is_position()) {
                    positions.insert(a.as_str());
                }
            }
            edges.entry(from.as_str()).or_default().push(to.as_str());
            if align {
                edges.entry(to.as_str()).or_default().push(from.as_str());
                placed.entry(to.as_str()).or_insert(id);
            }
        }
        // The roots: canvas lines and unplaced positions.
        let is_root = |a: &str| !positions.contains(a) || !placed.contains_key(a);
        let mut stack: Vec<&str> = edges
            .keys()
            .chain(&positions)
            .copied()
            .filter(|a| is_root(a))
            .collect();
        let mut reached: BTreeSet<&str> = BTreeSet::new();
        while let Some(a) = stack.pop() {
            if reached.insert(a) {
                stack.extend(edges.get(a).into_iter().flatten().copied());
            }
        }
        for (anchor, id) in placed {
            if !reached.contains(anchor) {
                self.push(
                    Code::SpacePlacement,
                    format!("constraints/{id}/to"),
                    format!(
                        "`{anchor}` has no position: its placements reach neither a canvas line nor an unplaced position"
                    ),
                );
            }
        }
    }

    fn token(&mut self, id: &str, token: &Token) {
        let p = format!("tokens/{id}");
        let durations = |v: &mut Self, min: i64, max: i64| {
            v.range(&p, "min_ms", min, 1, 10_000);
            v.range(&p, "max_ms", max, 1, 10_000);
            if min > max {
                v.push(
                    Code::Range,
                    p.as_str(),
                    format!("min_ms {min} exceeds max_ms {max}"),
                );
            }
        };
        match token {
            Token::Spring(t) => {
                self.range(&p, "duration_ms", t.duration_ms, 1, 5000);
                self.range(&p, "bounce_milli", t.bounce_milli, 0, 999);
            }
            Token::Bezier(t) => {
                self.range(&p, "x1_milli", t.x1_milli, 0, 1000);
                self.range(&p, "x2_milli", t.x2_milli, 0, 1000);
                self.range(&p, "y1_milli", t.y1_milli, -1000, 2000);
                self.range(&p, "y2_milli", t.y2_milli, -1000, 2000);
                durations(self, t.min_ms, t.max_ms);
            }
            Token::ExpIn(t) => {
                self.range(&p, "tau_ms", t.tau_ms, 1, 5000);
                durations(self, t.min_ms, t.max_ms);
            }
            Token::Linear(t) => durations(self, t.min_ms, t.max_ms),
            Token::Color(_) => {}
            Token::Palette(t) => {
                let n = i64::try_from(t.srgb.len()).unwrap_or(i64::MAX);
                self.range(&p, "palette length", n, 1, 16);
            }
            Token::Type(t) => {
                self.range(&p, "size_px", t.size_px, 1, 2000);
                self.range(&p, "weight", t.weight, 1, 1000);
                self.range(&p, "tracking_milli_em", t.tracking_milli_em, -200, 200);
                self.range(&p, "line_height_milli", t.line_height_milli, 500, 3000);
                if !matches!(
                    self.doc.assets.get(&t.font),
                    Some(Asset {
                        kind: AssetKind::Font,
                        ..
                    })
                ) {
                    self.push(
                        Code::DanglingReference,
                        format!("{p}/font"),
                        format!("`{}` is not a font asset", t.font),
                    );
                }
            }
        }
    }
}

/// Whether a spatial anchor points at something: a canvas line of `film`, or a layer's `x` or
/// `y` that is a `px` parameter (`spec/03` §10.1).
fn resolves(doc: &Document, parts: SpaceAnchorParts<'_>) -> bool {
    match doc.nodes.get(parts.node) {
        Some(Node::Layer(l)) if parts.is_position() => {
            matches!(l.props.get(parts.name), Some(PropValue::Px(_)))
        }
        _ => !parts.is_position() && parts.node == "film",
    }
}

/// Each parent's children: `(order, id)`, sorted.
type Children<'a> = BTreeMap<&'a Id, Vec<(&'a Order, &'a Id)>>;

enum Chain<'a> {
    /// The chain reaches `film`; the ancestors, nearest first.
    Root(Vec<&'a Id>),
    /// It loops.
    Cycle,
    /// It ends at a missing node, or at a parentless node that is not the root.
    Broken,
}
