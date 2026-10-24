//! Random documents shaped like real films, for property tests and fuzzing: scenes, text and
//! word-swap layers, motions on every curve kind, keyframes, and constraints between random
//! anchors. Most are valid; the tests keep the valid ones.

use std::collections::BTreeMap;

use atelier_doc::{Document, PrimitiveContracts, Value, encode, parse_document, validate};
use atelier_motion::Contracts;
use proptest::prelude::*;

#[derive(Clone, Debug)]
pub(crate) struct Plan {
    tempo: Option<(i64, i64, i64)>,
    film_sequence: bool,
    film_fixed: Option<i64>,
    scenes: Vec<ScenePlan>,
    constraints: Vec<(u8, usize, usize, i64, bool)>,
}

#[derive(Clone, Debug)]
struct ScenePlan {
    timing: (u8, i64),
    sequence: bool,
    overlap: Option<i64>,
    layers: Vec<LayerPlan>,
}

#[derive(Clone, Debug)]
struct LayerPlan {
    kind: u8,
    timing: (u8, i64),
    chars: usize,
    enter: Option<(u8, i64)>,
    exit: Option<i64>,
    keyframes: Vec<(bool, i64, bool)>,
}

fn s(v: &str) -> Value {
    Value::String(v.into())
}

fn obj(entries: Vec<(&str, Value)>) -> Value {
    Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect(),
    )
}

/// A sibling order key: `a`, `b`, … (a key cannot end in `0`).
fn order(i: usize) -> String {
    char::from(b'a' + u8::try_from(i).unwrap()).to_string()
}

fn ms(n: i64) -> Value {
    obj(vec![("ms", Value::Int(n))])
}

fn beats(n: i64) -> Value {
    obj(vec![("beats", Value::Int(n)), ("div", Value::Int(1))])
}

fn timing(mode: u8, n: i64, tempo: bool, fill_ok: bool) -> Value {
    // Mostly hug, as films are; fixed sizes are where conflicts come from.
    match mode % 10 {
        6 | 7 if fill_ok => obj(vec![("mode", s("fill"))]),
        8 => obj(vec![("mode", s("fixed")), ("duration", ms(n))]),
        9 if tempo => obj(vec![("mode", s("fixed")), ("duration", beats(1 + n % 24))]),
        _ => obj(vec![("mode", s("hug"))]),
    }
}

/// The type, color and placement every text primitive takes.
fn set_type(props: &mut BTreeMap<String, Value>) {
    props.insert("style".to_owned(), obj(vec![("token", s("type.display"))]));
    props.insert("color".to_owned(), obj(vec![("token", s("color.paper"))]));
    props.insert("align".to_owned(), obj(vec![("enum", s("center"))]));
    props.insert("x".to_owned(), obj(vec![("px", Value::Int(960))]));
    props.insert("y".to_owned(), obj(vec![("px", Value::Int(540))]));
}

/// A `grain_gradient@1` layer with no motion: it takes no time of its own.
fn gradient(parent: &str, order: &str) -> Value {
    obj(vec![
        ("kind", s("layer")),
        ("parent", s(parent)),
        ("order", s(order)),
        ("use", s("grain_gradient@1")),
        ("text_role", s("none")),
        ("timing", obj(vec![("mode", s("hug"))])),
        (
            "props",
            obj(vec![
                ("palette", obj(vec![("token", s("palette.field"))])),
                ("grain", obj(vec![("milli", Value::Int(60))])),
                ("flow", obj(vec![("milli", Value::Int(300))])),
            ]),
        ),
        ("motions", obj(vec![])),
        ("keyframes", obj(vec![])),
    ])
}

fn motion(role: &str, curve: &str, duration: Option<i64>) -> Value {
    styled(role, curve, duration, None)
}

/// A motion whose slot takes a `style` (`text@1`'s `enter` and `exit`).
fn styled(role: &str, curve: &str, duration: Option<i64>, style: Option<&str>) -> Value {
    let props = match style {
        Some(style) => obj(vec![("style", obj(vec![("enum", s(style))]))]),
        None => obj(vec![]),
    };
    let mut m = vec![
        ("role", s(role)),
        ("curve", s(curve)),
        ("cause", s("Test hareketi")),
        ("props", props),
    ];
    if let Some(d) = duration {
        m.push(("duration", ms(d)));
    }
    obj(m)
}

impl Plan {
    /// The document, and every anchor it has.
    #[expect(
        clippy::too_many_lines,
        reason = "the whole document shape in one place, as a JSON literal would be"
    )]
    fn build(&self) -> (Value, Vec<String>) {
        let tempo = self.tempo.is_some();
        let mut nodes = BTreeMap::new();
        let mut anchors = vec!["film.start".to_owned(), "film.end".to_owned()];
        let mut film = vec![
            ("kind", s("film")),
            ("genre", s("brand")),
            ("narrative_contract", s("Test filmi")),
            ("language", s("tr")),
            (
                "canvas",
                obj(vec![
                    ("width_px", Value::Int(1920)),
                    ("height_px", Value::Int(1080)),
                ]),
            ),
            (
                "fps",
                obj(vec![("num", Value::Int(60)), ("den", Value::Int(1))]),
            ),
            ("background", s("color.paper")),
            (
                "timing",
                match self.film_fixed {
                    Some(d) => obj(vec![("mode", s("fixed")), ("duration", ms(d))]),
                    None => obj(vec![("mode", s("hug"))]),
                },
            ),
            (
                "arrange",
                s(if self.film_sequence {
                    "sequence"
                } else {
                    "parallel"
                }),
            ),
        ];
        if let Some((bpm, origin, bar)) = self.tempo {
            film.push((
                "tempo",
                obj(vec![
                    ("bpm_milli", Value::Int(bpm)),
                    ("origin_ms", Value::Int(origin)),
                    ("beats_per_bar", Value::Int(bar)),
                ]),
            ));
        }
        nodes.insert("film".to_owned(), obj(film));
        for (i, scene) in self.scenes.iter().enumerate() {
            let id = format!("s{i}");
            let mut fields = vec![
                ("kind", s("scene")),
                ("parent", s("film")),
                ("order", s(&order(i))),
                ("intent", s("Test sahnesi")),
                ("product_truth", s("Test gerçeği")),
                (
                    "timing",
                    timing(scene.timing.0, scene.timing.1, tempo, !self.film_sequence),
                ),
                (
                    "arrange",
                    s(if scene.sequence {
                        "sequence"
                    } else {
                        "parallel"
                    }),
                ),
            ];
            if let (Some(overlap), true, true) = (scene.overlap, self.film_sequence, i > 0) {
                fields.push((
                    "transition_in",
                    obj(vec![
                        ("bond", s("none")),
                        ("overlap", ms(overlap)),
                        ("cause", s("Test geçişi")),
                    ]),
                ));
            }
            nodes.insert(id.clone(), obj(fields));
            anchors.push(format!("{id}.start"));
            anchors.push(format!("{id}.end"));
            for (j, layer) in scene.layers.iter().enumerate() {
                let lid = format!("l{i}_{j}");
                let mut motions = BTreeMap::new();
                let mut props = BTreeMap::new();
                let mut keyframes = BTreeMap::new();
                let primitive = match layer.kind % 3 {
                    0 => {
                        props.insert(
                            "text".to_owned(),
                            obj(vec![("text", s(&"a".repeat(layer.chars)))]),
                        );
                        set_type(&mut props);
                        if let Some((curve, d)) = layer.enter {
                            let reveal = Some("reveal");
                            let m = match curve % 3 {
                                0 => styled("enter", "spring.smooth", None, reveal),
                                1 => styled("enter", "spring.snappy", None, reveal),
                                _ => styled("enter", "ease.glide", Some(d), reveal),
                            };
                            motions.insert("enter".to_owned(), m);
                        }
                        if let Some(d) = layer.exit {
                            let m = styled("exit", "ease.exit", Some(d), Some("accelerate_out"));
                            motions.insert("exit".to_owned(), m);
                        }
                        "text@1"
                    }
                    1 => {
                        let n = 2 + layer.chars % 4;
                        let words = (0..n).map(|_| obj(vec![("text", s("kelime"))])).collect();
                        props.insert("words".to_owned(), obj(vec![("list", Value::Array(words))]));
                        let palettes = (0..n).map(|_| obj(vec![("token", s("palette.field"))]));
                        props.insert(
                            "palettes".to_owned(),
                            obj(vec![("list", Value::Array(palettes.collect()))]),
                        );
                        // `bg_sync` needs a gradient: one beside the word swap, hugging nothing.
                        let bg = format!("{lid}_bg");
                        nodes.insert(bg.clone(), gradient(&id, &format!("{}m", order(j))));
                        anchors.push(format!("{bg}.start"));
                        anchors.push(format!("{bg}.end"));
                        props.insert("bg_sync".to_owned(), obj(vec![("node", s(&bg))]));
                        set_type(&mut props);
                        let every = if tempo && layer.chars % 2 == 0 {
                            beats(1)
                        } else {
                            ms(300 + 10 * i64::try_from(layer.chars).unwrap())
                        };
                        props.insert("every".to_owned(), obj(vec![("time", every)]));
                        motions.insert(
                            "swap_out".to_owned(),
                            motion("standard", "ease.exit", Some(270)),
                        );
                        motions.insert(
                            "swap_in".to_owned(),
                            motion("standard", "ease.glide", Some(360)),
                        );
                        "word_swap@1"
                    }
                    _ => {
                        if let Some(d) = layer.exit {
                            motions.insert("exit".to_owned(), motion("exit", "ease.exit", Some(d)));
                        }
                        props.insert("color".to_owned(), obj(vec![("token", s("color.paper"))]));
                        "solid@1"
                    }
                };
                // `x` is animatable on text and word swaps; a solid has no position.
                let pinned: &[_] = if primitive == "solid@1" {
                    &[]
                } else {
                    &layer.keyframes
                };
                let mut previous: Option<String> = None;
                for (k, &(on_end, offset, chained)) in pinned.iter().enumerate() {
                    let kid = format!("k{k}");
                    let anchor = format!("{lid}.{}", if on_end { "end" } else { "start" });
                    // Inward from the anchor, now and then a little outside.
                    let offset = if on_end { -offset } else { offset };
                    let mut kf = vec![
                        ("property", s("x")),
                        (
                            "at",
                            obj(vec![("anchor", s(&anchor)), ("offset", ms(offset))]),
                        ),
                        ("value", obj(vec![("px", Value::Int(10 * offset))])),
                    ];
                    if let (true, Some(p)) = (chained, &previous) {
                        kf.push(("from", s(p)));
                        kf.push(("curve", s("ease.glide")));
                    }
                    keyframes.insert(kid.clone(), obj(kf));
                    previous = Some(kid);
                }
                for m in motions.keys() {
                    anchors.push(format!("{lid}.{m}.start"));
                    anchors.push(format!("{lid}.{m}.end"));
                }
                anchors.push(format!("{lid}.start"));
                anchors.push(format!("{lid}.end"));
                nodes.insert(
                    lid.clone(),
                    obj(vec![
                        ("kind", s("layer")),
                        ("parent", s(&id)),
                        ("order", s(&order(j))),
                        ("use", s(primitive)),
                        (
                            "text_role",
                            s(if primitive == "solid@1" {
                                "none"
                            } else {
                                "read"
                            }),
                        ),
                        (
                            "timing",
                            timing(layer.timing.0, layer.timing.1, tempo, !scene.sequence),
                        ),
                        ("props", Value::Object(props)),
                        ("motions", Value::Object(motions)),
                        ("keyframes", Value::Object(keyframes)),
                    ]),
                );
            }
        }
        let mut constraints = BTreeMap::new();
        for (k, &(kind, a, b, n, grid)) in self.constraints.iter().enumerate() {
            let from = s(&anchors[a % anchors.len()]);
            let to = s(&anchors[b % anchors.len()]);
            let cause = ("cause", s("Test kısıtı"));
            let c = match kind % 4 {
                0 => obj(vec![
                    ("kind", s("order")),
                    ("from", from),
                    ("to", to),
                    ("min_gap", ms(n)),
                    cause,
                ]),
                1 => obj(vec![
                    ("kind", s("offset")),
                    ("from", from),
                    ("to", to),
                    ("delta", ms(n / 2)),
                    cause,
                ]),
                2 => obj(vec![
                    ("kind", s("pin")),
                    ("anchor", to),
                    ("at_ms", Value::Int(n.abs() * 3)),
                    cause,
                ]),
                _ if tempo => obj(vec![
                    ("kind", s("snap")),
                    ("anchor", to),
                    ("grid", s(if grid { "bar" } else { "beat" })),
                    ("shift", ms(n / 20)),
                    cause,
                ]),
                _ => continue,
            };
            constraints.insert(format!("c{k}"), c);
        }
        let token = |fields: Vec<(&str, Value)>| obj(fields);
        let tokens = obj(vec![
            (
                "spring.smooth",
                token(vec![
                    ("kind", s("spring")),
                    ("duration_ms", Value::Int(500)),
                    ("bounce_milli", Value::Int(0)),
                    ("source", s("atelier.motion@1")),
                ]),
            ),
            (
                "spring.snappy",
                token(vec![
                    ("kind", s("spring")),
                    ("duration_ms", Value::Int(500)),
                    ("bounce_milli", Value::Int(150)),
                    ("source", s("atelier.motion@1")),
                ]),
            ),
            (
                "ease.glide",
                token(vec![
                    ("kind", s("bezier")),
                    ("x1_milli", Value::Int(0)),
                    ("y1_milli", Value::Int(250)),
                    ("x2_milli", Value::Int(0)),
                    ("y2_milli", Value::Int(950)),
                    ("min_ms", Value::Int(360)),
                    ("max_ms", Value::Int(780)),
                    ("source", s("atelier.motion@1")),
                ]),
            ),
            (
                "ease.exit",
                token(vec![
                    ("kind", s("exp_in")),
                    ("tau_ms", Value::Int(125)),
                    ("min_ms", Value::Int(270)),
                    ("max_ms", Value::Int(700)),
                    ("source", s("atelier.motion@1")),
                ]),
            ),
            (
                "color.paper",
                token(vec![
                    ("kind", s("color")),
                    ("srgb", s("#f2efe8")),
                    ("source", s("document")),
                ]),
            ),
            (
                "palette.field",
                token(vec![
                    ("kind", s("palette")),
                    ("srgb", Value::Array(vec![s("#2b2925"), s("#141311")])),
                    ("source", s("document")),
                ]),
            ),
            (
                "type.display",
                token(vec![
                    ("kind", s("type")),
                    ("font", s("font_display")),
                    ("size_px", Value::Int(96)),
                    ("weight", Value::Int(600)),
                    ("tracking_milli_em", Value::Int(-15)),
                    ("line_height_milli", Value::Int(1050)),
                    ("source", s("document")),
                ]),
            ),
        ]);
        let doc = obj(vec![
            ("schema", Value::Int(1)),
            ("nodes", Value::Object(nodes)),
            ("constraints", Value::Object(constraints)),
            ("tokens", tokens),
            (
                "assets",
                obj(vec![(
                    "font_display",
                    obj(vec![("kind", s("font")), ("note", s("Test yazısı"))]),
                )]),
            ),
            ("locks", obj(vec![])),
        ]);
        (doc, anchors)
    }

    /// The document if it parses and passes validation. Every layer obeys its primitive's
    /// contract; a plan that breaks one is a bug here, not a case to skip.
    pub(crate) fn document(&self) -> Option<Document> {
        let doc = parse_document(&encode(&self.build().0)).ok()?;
        if !validate(&doc).is_empty() {
            return None;
        }
        let broken = Contracts.check(&doc);
        assert!(
            broken.is_empty(),
            "the generator broke a contract: {broken:?}"
        );
        Some(doc)
    }
}

fn layer() -> impl Strategy<Value = LayerPlan> {
    (
        any::<u8>(),
        (any::<u8>(), 2000i64..12_000),
        1usize..60,
        prop::option::of((any::<u8>(), 360i64..=780)),
        prop::option::of(270i64..=700),
        prop::collection::vec((any::<bool>(), -50i64..800, any::<bool>()), 0..3),
    )
        .prop_map(|(kind, timing, chars, enter, exit, keyframes)| LayerPlan {
            kind,
            timing,
            chars,
            enter,
            exit,
            keyframes,
        })
}

fn scene() -> impl Strategy<Value = ScenePlan> {
    (
        (any::<u8>(), 3000i64..20_000),
        prop::bool::weighted(0.2),
        prop::option::of(0i64..400),
        prop::collection::vec(layer(), 0..4),
    )
        .prop_map(|(timing, sequence, overlap, layers)| ScenePlan {
            timing,
            sequence,
            overlap,
            layers,
        })
}

/// A plan with up to `scenes` scenes and `constraints` constraints.
pub(crate) fn plan(scenes: usize, constraints: usize) -> impl Strategy<Value = Plan> {
    (
        prop::option::weighted(
            0.8,
            (
                prop::sample::select(vec![60_000i64, 90_000, 100_000, 120_000, 123_456]),
                -1000i64..1000,
                1i64..=7,
            ),
        ),
        prop::bool::weighted(0.7),
        prop::option::weighted(0.05, 1000i64..30_000),
        prop::collection::vec(scene(), 1..=scenes),
        prop::collection::vec(
            (
                // Mostly `order`; equalities (`offset`, `pin`) between random anchors rarely
                // hold, so fewer of them.
                prop::sample::select(vec![0u8, 0, 0, 0, 1, 2, 3, 3]),
                any::<usize>(),
                any::<usize>(),
                -1500i64..3000,
                any::<bool>(),
            ),
            0..=constraints,
        ),
    )
        .prop_map(
            |(tempo, film_sequence, film_fixed, scenes, constraints)| Plan {
                tempo,
                film_sequence,
                film_fixed,
                scenes,
                constraints,
            },
        )
}
