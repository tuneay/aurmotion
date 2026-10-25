//! Space on random layouts (`spec/03` §10): random written positions and random `align` and
//! `gap` constraints over `ornekler/07`'s layers. Every valid layout either solves to the
//! independent Bellman–Ford values of `oracle::space` or is a coded, consistent report whose
//! remedies each break the cycle.

use std::sync::OnceLock;

use atelier_doc::{
    AlignConstraint, Branch, Constraint, Description, Document, GapConstraint, Id, Node, Outcome,
    PrimitiveContracts, PropValue, SpaceAnchor, canonical_bytes, parse_document, validate,
};
use atelier_motion::Contracts;
use atelier_solver::solve;
use proptest::prelude::*;

use crate::common::{birth, example, proposal_at, remedy_op, unsolved};
use crate::oracle::{coded, holds};

const LAYERS: [&str; 4] = ["title", "subtitle", "label", "mark"];
const X_LINES: [&str; 5] = ["left", "center_x", "right", "safe_left", "safe_right"];
const Y_LINES: [&str; 5] = ["top", "center_y", "bottom", "safe_top", "safe_bottom"];

fn base() -> &'static Document {
    static BASE: OnceLock<Document> = OnceLock::new();
    BASE.get_or_init(|| {
        let mut doc = example("07-uzamsal");
        doc.constraints.clear();
        doc
    })
}

/// An anchor on `axis` (0 = x): one of the four layers' positions or a canvas line.
fn anchor(axis: u8, pick: usize) -> SpaceAnchor {
    let (position, lines) = if axis == 0 {
        ("x", X_LINES)
    } else {
        ("y", Y_LINES)
    };
    let name = if pick.is_multiple_of(3) {
        format!("film.{}", lines[pick / 3 % lines.len()])
    } else {
        format!("{}.{position}", LAYERS[pick / 3 % LAYERS.len()])
    };
    SpaceAnchor::new(name).unwrap()
}

type Plan = (Vec<(i64, i64)>, Vec<(bool, u8, usize, usize, i64)>);

fn plan() -> impl Strategy<Value = Plan> {
    (
        prop::collection::vec((-300i64..2300, -300i64..1400), 4),
        prop::collection::vec(
            (
                any::<bool>(),
                0u8..2,
                any::<usize>(),
                any::<usize>(),
                -1500i64..1500,
            ),
            1..9,
        ),
    )
}

/// The layout for `plan`, if it passes validation and the contracts.
fn layout((positions, constraints): &Plan) -> Option<Document> {
    let mut doc = base().clone();
    for (layer, &(x, y)) in LAYERS.iter().zip(positions) {
        let Some(Node::Layer(l)) = doc.nodes.get_mut(*layer) else {
            unreachable!()
        };
        l.props.insert(Id::new("x").unwrap(), PropValue::Px(x));
        l.props.insert(Id::new("y").unwrap(), PropValue::Px(y));
    }
    for (k, &(align, axis, a, b, px)) in constraints.iter().enumerate() {
        let cause = Description::new("Bulanık yerleşim").unwrap();
        let (from, to) = (anchor(axis, a), anchor(axis, b));
        let c = if align {
            Constraint::Align(AlignConstraint {
                from,
                to,
                delta_px: px,
                cause,
            })
        } else {
            Constraint::Gap(GapConstraint {
                from,
                to,
                min_px: px,
                cause,
            })
        };
        doc.constraints.insert(Id::new(format!("c{k}")).unwrap(), c);
    }
    (validate(&doc).is_empty() && Contracts.check(&doc).is_empty()).then_some(doc)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn random_layouts_solve_or_report(plan in plan()) {
        let Some(doc) = layout(&plan) else { return Ok(()) };
        let once = solve(&doc);
        prop_assert_eq!(&solve(&doc), &once);
        let again = parse_document(&canonical_bytes(&doc).unwrap()).unwrap();
        prop_assert_eq!(&solve(&again), &once);
        match &once {
            Ok(sol) => prop_assert_eq!(holds(&doc, sol), Ok(())),
            Err(e) => prop_assert_eq!(coded(e), Ok(())),
        }
    }

    /// Constraint ids only name; renaming them all keeps every position.
    #[test]
    fn positions_do_not_depend_on_constraint_ids(plan in plan()) {
        let Some(doc) = layout(&plan) else { return Ok(()) };
        let Ok(sol) = solve(&doc) else { return Ok(()) };
        let mut renamed = doc.clone();
        let n = renamed.constraints.len();
        renamed.constraints = doc
            .constraints
            .iter()
            .enumerate()
            .map(|(i, (_, c))| (Id::new(format!("z{}", n - i)).unwrap(), c.clone()))
            .collect();
        let other = solve(&renamed).unwrap();
        prop_assert!(sol.space_anchors().eq(other.space_anchors()));
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// Every spatial remedy is a schema 2 record the pipeline accepts; once applied, the
    /// reported cycle is gone.
    #[test]
    fn spatial_remedies_break_their_cycles(plan in plan()) {
        let Some(doc) = layout(&plan) else { return Ok(()) };
        let Err(e) = solve(&doc) else { return Ok(()) };
        let Some(conflict) = e.space_conflict else { return Ok(()) };
        let mut born = Branch::new();
        prop_assert_eq!(born.submit(proposal_at(2, 1, birth(&doc)), unsolved()), Outcome::Accepted(1));
        let edges = |c: &atelier_doc::SpaceConflict| {
            c.cycle.iter().map(|e| (e.from.clone(), e.to.clone(), e.bound_px)).collect::<Vec<_>>()
        };
        for option in conflict.remedies.iter().flat_map(|r| &r.options) {
            let mut branch = born.clone();
            let outcome = branch.submit(proposal_at(2, 2, remedy_op(&doc, option)), unsolved());
            prop_assert_eq!(&outcome, &Outcome::Accepted(2), "{:?}", option);
            let after = branch.state().unwrap().document().unwrap();
            if let Err(again) = solve(&after)
                && let Some(other) = again.space_conflict
            {
                prop_assert_ne!(edges(&other), edges(&conflict), "{:?}", option);
            }
        }
    }
}
