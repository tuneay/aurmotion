//! Direct editing on the canvas (ADR 0093): a layer moved by dragging it and resized by the
//! handles on its selection. This is the hand's geometry only, in film pixels: which of the
//! layer's own parameters a drag may write (its `x` and `y`, its `size`), what each step writes
//! and where the outline goes meanwhile. Every step is a record through the editor; the frame
//! on the sheet stays the engine's, the outline shows where the hand put the layer until the
//! engine's bounds of the new state come.

use atelier_doc::{Constraint, Document, Node, PropValue, StateHash, Value};

/// A corner of a selection: where a handle is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    /// Top left.
    TopLeft,
    /// Top right.
    TopRight,
    /// Bottom left.
    BottomLeft,
    /// Bottom right.
    BottomRight,
}

impl Corner {
    /// The four corners, in the order the handles are drawn.
    pub const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];

    /// This corner of `ink` (`[left, top, right, bottom]`).
    #[must_use]
    pub fn of(self, ink: [f64; 4]) -> [f64; 2] {
        match self {
            Corner::TopLeft => [ink[0], ink[1]],
            Corner::TopRight => [ink[2], ink[1]],
            Corner::BottomLeft => [ink[0], ink[3]],
            Corner::BottomRight => [ink[2], ink[3]],
        }
    }

    /// The corner across from this one: what stays put while this one is dragged.
    #[must_use]
    pub fn opposite(self) -> Corner {
        match self {
            Corner::TopLeft => Corner::BottomRight,
            Corner::TopRight => Corner::BottomLeft,
            Corner::BottomLeft => Corner::TopRight,
            Corner::BottomRight => Corner::TopLeft,
        }
    }

    /// Its name, for the handle's tip and accessibility label.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Corner::TopLeft => "Sol üst tutamak",
            Corner::TopRight => "Sağ üst tutamak",
            Corner::BottomLeft => "Sol alt tutamak",
            Corner::BottomRight => "Sağ alt tutamak",
        }
    }
}

/// What a layer's parameters let the hand do: each axis of its position that the `x` or `y`
/// parameter places, and its size if a `size` parameter sets it, with their values now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grip {
    /// The `x` parameter, when it places the layer: not keyframed, not placed by an `align`.
    pub x: Option<i64>,
    /// The `y` parameter, likewise.
    pub y: Option<i64>,
    /// The `size` parameter (pixels), when the layer has one: `mark@1`'s extent.
    pub size: Option<i64>,
    /// Why an axis is held, in words, when one is.
    pub held: Option<String>,
}

impl Grip {
    /// Whether a drag moves the layer at all.
    #[must_use]
    pub fn moves(&self) -> bool {
        self.x.is_some() || self.y.is_some()
    }
}

/// What the hand may do to layer `id` of `doc`; `None` when it is not a layer. An axis whose
/// position comes from keyframes or from an `align` constraint is held: the parameter does not
/// place it there (`spec/02` §6, `spec/03` §10.4), so writing it would not move the layer.
#[must_use]
pub fn grip(doc: &Document, id: &str) -> Option<Grip> {
    let Some(Node::Layer(layer)) = doc.nodes.get(id) else {
        return None;
    };
    let px = |name: &str| match layer.props.get(name) {
        Some(PropValue::Px(v)) => Some(*v),
        _ => None,
    };
    let mut held = Vec::new();
    let mut axis = |name: &str| {
        let value = px(name)?;
        if layer
            .keyframes
            .values()
            .any(|k| k.property.as_str() == name)
        {
            held.push(format!("{name} anahtar karelerde"));
            return None;
        }
        let placed = format!("{id}.{name}");
        if doc
            .constraints
            .values()
            .any(|c| matches!(c, Constraint::Align(a) if a.to.as_str() == placed))
        {
            held.push(format!("{name} bir hizalama kısıtında"));
            return None;
        }
        Some(value)
    };
    let (x, y) = (axis("x"), axis("y"));
    Some(Grip {
        x,
        y,
        size: px("size"),
        held: (!held.is_empty()).then(|| held.join(", ")),
    })
}

/// A drag in progress on a layer.
#[derive(Clone, Debug, PartialEq)]
pub enum Hand {
    /// Moving it: where the press was and the ink then.
    Move {
        /// The layer.
        layer: String,
        /// The press, film pixels.
        from: [f64; 2],
        /// The ink at the press.
        ink: [f64; 4],
        /// The layer's free axes and their values at the press.
        grip: Grip,
    },
    /// Resizing it by a handle: the opposite corner stays where it is.
    Resize {
        /// The layer.
        layer: String,
        /// The corner pressed.
        corner: Corner,
        /// The ink at the press.
        ink: [f64; 4],
        /// The layer's parameters at the press; its size is set.
        grip: Grip,
    },
}

/// One step of a drag: the writes, and where the hand put the ink.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The layer's parameters as the step writes them, the same paths every step of a drag.
    pub writes: Vec<(String, Value)>,
    /// Where the ink is after the step, film pixels.
    pub ink: [f64; 4],
}

fn px(v: i64) -> Value {
    Value::Object(std::collections::BTreeMap::from([(
        "px".to_owned(),
        Value::Int(v),
    )]))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a rounded film pixel, far below i64's range"
)]
fn round(v: f64) -> i64 {
    v.round() as i64
}

impl Hand {
    /// The layer.
    #[must_use]
    pub fn layer(&self) -> &str {
        match self {
            Hand::Move { layer, .. } | Hand::Resize { layer, .. } => layer,
        }
    }

    /// The history entry's label.
    #[must_use]
    pub fn label(&self) -> String {
        match self {
            Hand::Move { layer, .. } => format!("{layer}: konum"),
            Hand::Resize { layer, .. } => format!("{layer}: boyut"),
        }
    }

    /// The step with the pointer at `at`, film pixels. A move writes each free axis the whole
    /// pixels the pointer went; a resize scales the layer about the opposite corner by the
    /// pointer's way along the diagonal, the size a whole pixel and at least one, and moves the
    /// layer so that corner stays put on its free axes.
    #[must_use]
    pub fn step(&self, at: [f64; 2]) -> Step {
        match self {
            Hand::Move {
                layer,
                from,
                ink,
                grip,
            } => {
                let d = [round(at[0] - from[0]), round(at[1] - from[1])];
                let mut writes = Vec::new();
                let mut moved = *ink;
                for (axis, value, i) in [("x", grip.x, 0), ("y", grip.y, 1)] {
                    if let Some(v) = value {
                        writes.push((format!("nodes/{layer}/props/{axis}"), px(v + d[i])));
                        #[expect(clippy::cast_precision_loss, reason = "film pixels, small")]
                        let by = d[i] as f64;
                        moved[i] += by;
                        moved[i + 2] += by;
                    }
                }
                Step { writes, ink: moved }
            }
            Hand::Resize {
                layer,
                corner,
                ink,
                grip,
            } => {
                let size = grip.size.unwrap_or(1).max(1);
                let pin = corner.opposite().of(*ink);
                let pulled = corner.of(*ink);
                let diagonal = [pulled[0] - pin[0], pulled[1] - pin[1]];
                let length = diagonal[0] * diagonal[0] + diagonal[1] * diagonal[1];
                let along = if length > 0.0 {
                    ((at[0] - pin[0]) * diagonal[0] + (at[1] - pin[1]) * diagonal[1]) / length
                } else {
                    1.0
                };
                #[expect(clippy::cast_precision_loss, reason = "a size in pixels, small")]
                let new_size = round(along * size as f64).max(1);
                #[expect(clippy::cast_precision_loss, reason = "sizes in pixels, small")]
                let ratio = new_size as f64 / size as f64;
                let mut writes = vec![(format!("nodes/{layer}/props/size"), px(new_size))];
                let center = [f64::midpoint(ink[0], ink[2]), f64::midpoint(ink[1], ink[3])];
                let mut out = [0.0; 4];
                for (axis, value, i) in [("x", grip.x, 0), ("y", grip.y, 1)] {
                    // A free axis keeps the opposite corner; a held one keeps the center.
                    let fixed = if value.is_some() { pin[i] } else { center[i] };
                    out[i] = fixed + ratio * (ink[i] - fixed);
                    out[i + 2] = fixed + ratio * (ink[i + 2] - fixed);
                    if let Some(v) = value {
                        #[expect(clippy::cast_precision_loss, reason = "film pixels, small")]
                        let placed = pin[i] - ratio * (pin[i] - v as f64);
                        writes.push((format!("nodes/{layer}/props/{axis}"), px(round(placed))));
                    }
                }
                Step { writes, ink: out }
            }
        }
    }
}

/// A step of a drag the hand made: where the pointer was, film pixels, and its input's time.
pub type Place = ([f64; 2], f64);

/// A drag's pace (ADR 0093): one step goes to the engine at a time. While the frame of the
/// step written last is being drawn, the hand's newest place waits, a newer one replacing it;
/// once that frame is on the sheet the waiting step is written, and at the release it is
/// written at once. Without it every pointer event is a record and a new state, and the engine
/// never draws one before the next replaces it: the sheet keeps the drag's first frame until
/// the release (measured, A7.3 report §5).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pace {
    /// The state of the step written last whose frame is awaited, and its input's time.
    awaited: Option<(StateHash, f64)>,
    /// The hand's newest place, waiting for that frame.
    waiting: Option<Place>,
}

impl Pace {
    /// The hand moved: the step to write now, or `None` when it waits for the frame.
    pub fn moved(&mut self, place: Place) -> Option<Place> {
        if self.awaited.is_some() {
            self.waiting = Some(place);
            None
        } else {
            self.waiting = None;
            Some(place)
        }
    }

    /// The step of the input at `input` was written and reached `state`: its frame is awaited.
    pub fn wrote(&mut self, state: StateHash, input: f64) {
        self.awaited = Some((state, input));
    }

    /// A frame of `state` is on the sheet: when it is the awaited one, its input's time.
    pub fn arrived(&mut self, state: StateHash) -> Option<f64> {
        let (awaited, input) = self.awaited?;
        (awaited == state).then(|| {
            self.awaited = None;
            input
        })
    }

    /// The frame of `state` could not be drawn: the next step does not wait for it.
    pub fn failed(&mut self, state: StateHash) {
        if self.awaited.is_some_and(|(s, _)| s == state) {
            self.awaited = None;
        }
    }

    /// The step that waited, now that no frame is awaited.
    pub fn ready(&mut self) -> Option<Place> {
        if self.awaited.is_some() {
            return None;
        }
        self.waiting.take()
    }

    /// The pointer let go: the step that waited is the drag's end, written now.
    pub fn released(&mut self) -> Option<Place> {
        self.waiting.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/first-frame.json");
    const TEXT: &[u8] =
        include_bytes!("../../../../crates/atelier-engine/tests/frames/text-frame.json");

    fn int(v: &Value) -> i64 {
        v.get("px").and_then(Value::as_int).unwrap()
    }

    #[test]
    fn a_drag_writes_a_step_a_frame_and_its_last_place_at_the_release() {
        let mut pace = Pace::default();
        let (a, b) = (StateHash([1; 32]), StateHash([2; 32]));
        // The first step is written; its frame is awaited.
        assert_eq!(pace.moved(([1.0, 0.0], 0.1)), Some(([1.0, 0.0], 0.1)));
        pace.wrote(a, 0.1);
        // Meanwhile the hand moves twice: the newest place waits, the other is gone.
        assert_eq!(pace.moved(([2.0, 0.0], 0.2)), None);
        assert_eq!(pace.moved(([3.0, 0.0], 0.3)), None);
        assert_eq!(pace.ready(), None, "the frame is not on the sheet yet");
        // Another state's frame is not the awaited one.
        assert_eq!(pace.arrived(b), None);
        assert_eq!(
            pace.arrived(a),
            Some(0.1),
            "the latency starts at its input"
        );
        assert_eq!(pace.ready(), Some(([3.0, 0.0], 0.3)));
        pace.wrote(b, 0.3);
        // A failed frame does not hold the drag.
        pace.failed(b);
        assert_eq!(pace.moved(([4.0, 0.0], 0.4)), Some(([4.0, 0.0], 0.4)));
        pace.wrote(a, 0.4);
        assert_eq!(pace.moved(([5.0, 0.0], 0.5)), None);
        // The release writes the hand's last place whether or not a frame is awaited.
        assert_eq!(pace.released(), Some(([5.0, 0.0], 0.5)));
        assert_eq!(pace.released(), None);
    }

    #[test]
    fn a_layer_moves_on_its_free_axes_by_whole_pixels() {
        let doc = atelier_doc::parse_document(FIRST).unwrap();
        let grip = grip(&doc, "mark").unwrap();
        assert!(grip.moves() && grip.held.is_none());
        let (x, y) = (grip.x.unwrap(), grip.y.unwrap());
        let hand = Hand::Move {
            layer: "mark".into(),
            from: [600.0, 300.0],
            ink: [500.0, 200.0, 700.0, 400.0],
            grip,
        };
        let step = hand.step([612.4, 289.6]);
        let paths: Vec<&str> = step.writes.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(paths, ["nodes/mark/props/x", "nodes/mark/props/y"]);
        assert_eq!(int(&step.writes[0].1), x + 12);
        assert_eq!(int(&step.writes[1].1), y - 10);
        assert_eq!(step.ink, [512.0, 190.0, 712.0, 390.0]);
        // A step back onto the press writes the values the layer had: the same paths.
        let still = hand.step([600.2, 300.3]);
        assert_eq!(int(&still.writes[0].1), x);
        assert_eq!(still.writes.len(), 2);
        assert_eq!(hand.label(), "mark: konum");
    }

    #[test]
    fn a_keyframed_axis_is_held_and_said() {
        let doc = atelier_doc::parse_document(TEXT).unwrap();
        // `line`'s x travels on keyframes; its y is free. Text has no size.
        let grip = grip(&doc, "line").unwrap();
        assert_eq!(grip.x, None);
        assert!(grip.y.is_some());
        assert_eq!(grip.size, None);
        assert!(grip.held.as_deref().unwrap().contains("anahtar kare"));
        let hand = Hand::Move {
            layer: "line".into(),
            from: [0.0, 0.0],
            ink: [0.0, 0.0, 10.0, 10.0],
            grip,
        };
        let step = hand.step([30.0, 5.0]);
        assert_eq!(step.writes.len(), 1, "only y");
        assert_eq!(step.ink, [0.0, 5.0, 10.0, 15.0]);
        assert!(grip_of_film_is_none(&doc));
    }

    fn grip_of_film_is_none(doc: &Document) -> bool {
        grip(doc, "film").is_none() && grip(doc, "nothing").is_none()
    }

    #[test]
    fn an_aligned_axis_is_held() {
        let doc = String::from_utf8(FIRST.to_vec()).unwrap();
        let doc = doc.replacen(
            r#""constraints": {"#,
            r#""constraints": { "mark_centered": { "kind": "align", "from": "film.center_x", "to": "mark.x", "delta_px": 0, "cause": "Ortada." },"#,
            1,
        );
        let doc = doc.replacen(r#""schema": 1"#, r#""schema": 2"#, 1);
        let doc = atelier_doc::parse_document(doc.as_bytes()).unwrap();
        let grip = grip(&doc, "mark").unwrap();
        assert_eq!(grip.x, None);
        assert!(grip.y.is_some());
        assert!(grip.held.unwrap().contains("hizalama"));
    }

    #[test]
    fn a_handle_scales_about_the_opposite_corner() {
        let grip = Grip {
            x: Some(600),
            y: Some(300),
            size: Some(200),
            held: None,
        };
        // A 200 px mark centered on (600, 300).
        let ink = [500.0, 200.0, 700.0, 400.0];
        let hand = Hand::Resize {
            layer: "mark".into(),
            corner: Corner::BottomRight,
            ink,
            grip: grip.clone(),
        };
        // Half again along the diagonal: 300 px, the top left corner where it was.
        let step = hand.step([800.0, 500.0]);
        let values: Vec<i64> = step.writes.iter().map(|(_, v)| int(v)).collect();
        assert_eq!(values, [300, 650, 350]);
        assert_eq!(step.ink, [500.0, 200.0, 800.0, 500.0]);
        assert_eq!(hand.label(), "mark: boyut");
        // Past the opposite corner the size stays one pixel.
        assert_eq!(int(&hand.step([0.0, 0.0]).writes[0].1), 1);
        // From the top left the bottom right stays.
        let hand = Hand::Resize {
            layer: "mark".into(),
            corner: Corner::TopLeft,
            ink,
            grip,
        };
        let step = hand.step([600.0, 300.0]);
        let values: Vec<i64> = step.writes.iter().map(|(_, v)| int(v)).collect();
        assert_eq!(values, [100, 650, 350]);
        assert_eq!(step.ink, [600.0, 300.0, 700.0, 400.0]);
        assert_eq!(Corner::TopLeft.opposite(), Corner::BottomRight);
    }
}
