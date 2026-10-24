//! Conflict reports (`spec/03` §7) and the other solver codes (§7.6).

use atelier_doc::{Branch, Document, Outcome};
use atelier_doc::{
    Change, Code, Conflict, ConflictCode, Constraint, CycleEdge, Fix, Id, KeyframeAt, Node, Pin,
    Remedy, Shorten, SnapAttempt, Time, Value,
};
use atelier_solver::solve;

use crate::common::{birth, example, proposal, r, remedy_op, unsolved};

fn edge(from: &str, to: &str, bound: i64, sources: &[&str]) -> CycleEdge {
    CycleEdge {
        from: from.into(),
        to: to.into(),
        bound_ms: r(bound, 1),
        sources: sources.iter().map(|&s| s.to_owned()).collect(),
    }
}

fn fix(path: &str, change: Change) -> Fix {
    Fix {
        path: path.into(),
        change,
    }
}

fn remedy(edge: i64, source: &str, options: Vec<Fix>) -> Remedy {
    Remedy {
        edge,
        source: source.into(),
        options,
    }
}

/// `spec/ornekler/README.md` §04, the whole report.
#[test]
fn ornek_04_the_report() {
    let e = solve(&example("04-celiski")).unwrap_err();
    assert_eq!(e.issues.len(), 1);
    assert_eq!(e.issues[0].code, Code::Infeasible);
    let want = Conflict {
        code: ConflictCode::Infeasible,
        excess_ms: r(200, 1),
        cycle: vec![
            edge(
                "closing.end",
                "s2.end",
                0,
                &["timing:closing", "containment:closing"],
            ),
            edge("s2.end", "s2.start", -2000, &["timing:s2"]),
            edge("s2.start", "closing.start", 0, &["containment:closing"]),
            edge(
                "closing.start",
                "closing.enter.start",
                0,
                &["motion_role:closing.enter", "containment:closing.enter"],
            ),
            edge(
                "closing.enter.start",
                "closing.enter.end",
                600,
                &["motion_duration:closing.enter"],
            ),
            edge(
                "closing.enter.end",
                "closing.exit.start",
                1300,
                &["reading:closing"],
            ),
            edge(
                "closing.exit.start",
                "closing.exit.end",
                300,
                &["motion_duration:closing.exit"],
            ),
            edge(
                "closing.exit.end",
                "closing.end",
                0,
                &["motion_role:closing.exit", "containment:closing.exit"],
            ),
        ],
        snap: None,
        remedies: vec![
            // The scene: 5 beats, or at least 2200 ms.
            remedy(
                1,
                "timing:s2",
                vec![
                    fix("nodes/s2/timing", Change::FixedAtLeast(Time::beats(5, 1))),
                    fix("nodes/s2/timing", Change::FixedAtLeast(Time::ms(2200))),
                ],
            ),
            // The entrance: 400 ms is inside ease.glide's 360–780.
            remedy(
                4,
                "motion_duration:closing.enter",
                vec![fix(
                    "nodes/closing/motions/enter/duration",
                    Change::AtMost(Time::ms(400)),
                )],
            ),
            // The text: 26 → 22 characters.
            remedy(
                5,
                "reading:closing",
                vec![fix(
                    "nodes/closing/props/text",
                    Change::ShortenText(Shorten {
                        by: 4,
                        to_at_most: 22,
                    }),
                )],
            ),
            // No remedy for the exit: 300 − 200 is under ease.exit's 270.
        ],
    };
    assert_eq!(e.conflict, Some(Box::new(want)));
}

fn pinned_at(ms: i64) -> Document {
    let mut doc = example("05-elle-sabitleme");
    let Some(Constraint::Pin(pin)) = doc.constraints.get_mut("hero_lands") else {
        unreachable!()
    };
    pin.at_ms = ms;
    doc
}

/// `spec/ornekler/README.md` §05: at 1300 the reading window drops to 500 ms, 50 short.
#[test]
fn ornek_05_the_pin_limit() {
    let e = solve(&pinned_at(1300)).unwrap_err();
    let conflict = e.conflict.unwrap();
    assert_eq!(conflict.code, ConflictCode::Infeasible);
    assert_eq!(conflict.excess_ms, r(50, 1));
    assert_eq!(
        conflict.cycle,
        [
            edge(
                "film.start",
                "s1.start",
                0,
                &["sequence:film:s1", "containment:s1"]
            ),
            edge("s1.start", "title.start", 0, &["containment:title"]),
            edge(
                "title.start",
                "title.enter.start",
                0,
                &["motion_role:title.enter", "containment:title.enter"]
            ),
            edge(
                "title.enter.start",
                "title.enter.end",
                500,
                &["motion_duration:title.enter"]
            ),
            edge(
                "title.enter.end",
                "title.exit.start",
                550,
                &["reading:title"]
            ),
            edge(
                "title.exit.start",
                "title.exit.end",
                300,
                &["motion_duration:title.exit"]
            ),
            edge(
                "title.exit.end",
                "hero.start",
                0,
                &["constraint:title_clears_for_hero"]
            ),
            edge(
                "hero.start",
                "film.start",
                -1300,
                &["constraint:hero_lands"]
            ),
        ]
    );
    assert_eq!(
        conflict.remedies,
        [
            remedy(
                3,
                "motion_duration:title.enter",
                vec![fix(
                    "nodes/title/motions/enter/curve",
                    Change::SpringAtMost(450)
                )]
            ),
            remedy(
                4,
                "reading:title",
                vec![fix(
                    "nodes/title/props/text",
                    Change::ShortenText(Shorten {
                        by: 1,
                        to_at_most: 10
                    })
                )]
            ),
            remedy(
                6,
                "constraint:title_clears_for_hero",
                vec![
                    fix(
                        "constraints/title_clears_for_hero/delta",
                        Change::AtMost(Time::ms(-50))
                    ),
                    fix("constraints/title_clears_for_hero", Change::Remove),
                ]
            ),
            remedy(
                7,
                "constraint:hero_lands",
                vec![
                    fix("constraints/hero_lands/at_ms", Change::AtLeastMs(1350)),
                    fix("constraints/hero_lands", Change::Remove),
                ]
            ),
        ]
    );
    // The limit itself solves.
    assert!(solve(&pinned_at(1350)).is_ok());
}

fn cut_early() -> Document {
    let mut doc = example("02-kart-basliktan-sonra");
    doc.constraints.insert(
        Id::new("cut_early").unwrap(),
        Constraint::Pin(Pin {
            anchor: atelier_doc::Anchor::new("s2.start").unwrap(),
            at_ms: 3000,
            cause: atelier_doc::Description::new("Müşteri kesmeyi 3 sn'de istiyor").unwrap(),
        }),
    );
    doc
}

/// M2's word swap in a fixed 3000 ms: five words at one beat (90 BPM) need 3333.33 ms.
fn swaps_squeezed() -> Document {
    let mut doc = example("03-m2-0001-54-67");
    let Some(Node::Layer(words)) = doc.nodes.get_mut("s17_words") else {
        unreachable!()
    };
    words.timing = atelier_doc::Timing::Fixed(atelier_doc::Fixed {
        duration: Time::ms(3000),
    });
    doc
}

/// M2's first swap held back: it may not end before 1000 ms, but it ends at one beat.
fn swap_held() -> Document {
    let mut doc = example("03-m2-0001-54-67");
    doc.constraints.insert(
        Id::new("first_swap_late").unwrap(),
        Constraint::Order(atelier_doc::OrderConstraint {
            from: atelier_doc::Anchor::new("s17_words.start").unwrap(),
            to: atelier_doc::Anchor::new("s17_words.swap_out.end").unwrap(),
            min_gap: Time::ms(1000),
            cause: atelier_doc::Description::new("İlk takas bir saniye beklesin").unwrap(),
        }),
    );
    doc
}

/// R11's remedy is the primitive's relaxation (ADR 0028): `every`, moved until the cycle
/// loses its excess, measured over every edge `every` bounds.
#[test]
fn primitive_rules_relax_through_their_parameter() {
    let e = solve(&swaps_squeezed()).unwrap_err();
    let c = e.conflict.unwrap();
    assert_eq!(c.excess_ms, r(1000, 3));
    let words = c
        .remedies
        .iter()
        .find(|m| m.source == "primitive:s17_words:words")
        .unwrap();
    // 5 · every' ≤ 3000: every ≤ 600 ms; no whole beat fits, and 600 ≥ 6 × 50 ms ("ProRes").
    assert_eq!(
        words.options,
        [fix(
            "nodes/s17_words/props/every",
            Change::AtMost(Time::ms(600))
        )]
    );

    let e = solve(&swap_held()).unwrap_err();
    let c = e.conflict.unwrap();
    assert_eq!(c.excess_ms, r(1000, 3));
    let held = c
        .remedies
        .iter()
        .find(|m| m.source == "primitive:s17_words:swap_out")
        .unwrap();
    // The edge is the equality's backward half: every must grow to 1000 ms, two whole beats.
    assert_eq!(
        held.options,
        [
            fix(
                "nodes/s17_words/props/every",
                Change::AtLeast(Time::beats(2, 1))
            ),
            fix(
                "nodes/s17_words/props/every",
                Change::AtLeast(Time::ms(1000))
            ),
        ]
    );
}

/// A pin before the downbeat blocks the snap that would cut there.
#[test]
fn snap_blocked_names_the_snap_and_the_pin() {
    let e = solve(&cut_early()).unwrap_err();
    assert_eq!(e.issues[0].code, Code::SnapBlocked);
    assert_eq!(e.issues[0].path, "constraints/cut_on_downbeat");
    let c = e.conflict.unwrap();
    assert_eq!(c.code, ConflictCode::SnapBlocked);
    assert_eq!(c.excess_ms, r(1000, 1));
    assert_eq!(
        c.snap,
        Some(SnapAttempt {
            constraint: Id::new("cut_on_downbeat").unwrap(),
            natural_ms: r(3000, 1),
            candidate_ms: r(4000, 1),
        })
    );
    assert_eq!(
        c.cycle,
        [
            edge(
                "film.start",
                "s2.start",
                4000,
                &["constraint:cut_on_downbeat"]
            ),
            edge("s2.start", "film.start", -3000, &["constraint:cut_early"]),
        ]
    );
    assert_eq!(
        c.remedies,
        [
            remedy(
                0,
                "constraint:cut_on_downbeat",
                vec![
                    fix("constraints/cut_on_downbeat", Change::Remove),
                    fix(
                        "constraints/cut_on_downbeat/shift",
                        Change::Set(Value::Object([("ms".to_owned(), Value::Int(-1000))].into()))
                    ),
                    fix(
                        "constraints/cut_on_downbeat/grid",
                        Change::Set(Value::String("beat".into()))
                    ),
                ]
            ),
            remedy(
                1,
                "constraint:cut_early",
                vec![
                    fix("constraints/cut_early/at_ms", Change::AtLeastMs(4000)),
                    fix("constraints/cut_early", Change::Remove),
                ]
            ),
        ]
    );
}

#[test]
fn time_range_past_one_hour() {
    let mut doc = example("01-tek-baslik");
    let Some(Constraint::Order(hold)) = doc.constraints.get_mut("title_hold") else {
        unreachable!()
    };
    hold.min_gap = Time::ms(3_600_000);
    let e = solve(&doc).unwrap_err();
    assert_eq!(e.issues[0].code, Code::TimeRange);
    assert_eq!(e.conflict, None);
}

fn keyframe_offsets(from_ms: i64, to_ms: i64) -> Vec<(Code, String)> {
    let mut doc = example("05-elle-sabitleme");
    let Some(Node::Layer(hero)) = doc.nodes.get_mut("hero") else {
        unreachable!()
    };
    for (k, ms) in [("scale_from", from_ms), ("scale_to", to_ms)] {
        let kf = hero.keyframes.get_mut(k).unwrap();
        kf.at = KeyframeAt {
            anchor: kf.at.anchor.clone(),
            offset: Time::ms(ms),
        };
    }
    match solve(&doc) {
        Ok(_) => Vec::new(),
        Err(e) => e.issues.into_iter().map(|i| (i.code, i.path)).collect(),
    }
}

#[test]
fn keyframe_checks() {
    assert_eq!(keyframe_offsets(0, 400), []);
    assert_eq!(
        keyframe_offsets(0, 1500),
        [],
        "the span is closed: [start, end]"
    );
    let to = "nodes/hero/keyframes/scale_to".to_owned();
    assert_eq!(
        keyframe_offsets(0, 1501),
        [(Code::KeyframeOutsideSpan, to.clone())]
    );
    assert_eq!(
        keyframe_offsets(0, -1),
        [
            (Code::KeyframeOutsideSpan, to.clone()),
            (Code::KeyframeOrder, to.clone())
        ]
    );
    assert_eq!(
        keyframe_offsets(400, 400),
        [
            (Code::KeyframeCollision, to.clone()),
            (Code::KeyframeOrder, to.clone())
        ]
    );
    assert_eq!(keyframe_offsets(400, 0), [(Code::KeyframeOrder, to)]);
}

/// Every option is a record the pipeline accepts at a writable path, and once applied the
/// reported cycle is gone: the document solves, or reports another cycle.
#[test]
fn every_remedy_is_writable_and_breaks_its_cycle() {
    // The documents and how many options their reports carry at least.
    for (doc, least) in [
        (example("04-celiski"), 3),
        (pinned_at(1300), 3),
        (cut_early(), 3),
        (swaps_squeezed(), 2),
        (swap_held(), 2),
    ] {
        let conflict = solve(&doc).unwrap_err().conflict.unwrap();
        let mut born = Branch::new();
        assert_eq!(
            born.submit(proposal(1, birth(&doc)), unsolved()),
            Outcome::Accepted(1)
        );
        let path = |c: &Conflict| {
            c.cycle
                .iter()
                .map(|e| (e.from.clone(), e.to.clone()))
                .collect::<Vec<_>>()
        };
        let mut seen = 0;
        for remedy in &conflict.remedies {
            for option in &remedy.options {
                let mut branch = born.clone();
                let outcome = branch.submit(proposal(2, remedy_op(&doc, option)), unsolved());
                assert_eq!(outcome, Outcome::Accepted(2), "{option:?}");
                let after = branch.state().unwrap().document().unwrap();
                if let Err(e) = solve(&after) {
                    let other = e
                        .conflict
                        .unwrap_or_else(|| panic!("{option:?}: {:?}", e.issues));
                    // The same anchors may not close a positive cycle again.
                    assert_ne!(path(&other), path(&conflict), "{option:?}");
                }
                seen += 1;
            }
        }
        assert!(seen >= least, "{seen} options");
    }
}
