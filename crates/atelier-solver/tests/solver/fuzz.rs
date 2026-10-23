//! Fuzzing on the stable toolchain: the solver never panics on a valid document; every
//! outcome is a solution that satisfies every rule or a coded report.

use std::sync::OnceLock;

use atelier_doc::{
    Anchor, Branch, Constraint, Description, Document, Grid, Id, Node, OrderConstraint, Outcome,
    Pin, Snap, Time, validate,
};
use atelier_solver::solve;
use proptest::prelude::*;

use crate::common::{birth, example, proposal, remedy_op, unsolved};
use crate::films::plan;
use crate::oracle::{coded, holds};

const EXAMPLES: [&str; 5] = [
    "01-tek-baslik",
    "02-kart-basliktan-sonra",
    "03-m2-0001-54-67",
    "04-celiski",
    "05-elle-sabitleme",
];

fn examples() -> &'static [Document] {
    static ALL: OnceLock<Vec<Document>> = OnceLock::new();
    ALL.get_or_init(|| EXAMPLES.iter().map(|n| example(n)).collect())
}

fn anchors(doc: &Document) -> Vec<String> {
    let mut out = Vec::new();
    for (id, node) in &doc.nodes {
        out.push(format!("{id}.start"));
        out.push(format!("{id}.end"));
        if let Node::Layer(layer) = node {
            for m in layer.motions.keys() {
                out.push(format!("{id}.{m}.start"));
                out.push(format!("{id}.{m}.end"));
            }
        }
    }
    out
}

fn check(doc: &Document) -> Result<(), TestCaseError> {
    match solve(doc) {
        Ok(sol) => prop_assert_eq!(holds(doc, &sol), Ok(())),
        Err(e) => prop_assert_eq!(coded(&e), Ok(())),
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    #[test]
    fn random_films_never_crash(plan in plan(6, 10)) {
        if let Some(doc) = plan.document() {
            check(&doc)?;
        }
    }

    #[test]
    fn edited_examples_never_crash(
        i in 0..EXAMPLES.len(),
        edits in prop::collection::vec((0u8..4, any::<usize>(), any::<usize>(), -3000i64..6000), 1..5),
        bpm in prop::option::of(20_000i64..=400_000),
    ) {
        let mut doc = examples()[i].clone();
        let all = anchors(&doc);
        let pick = |n: usize| Anchor::new(all[n % all.len()].clone()).unwrap();
        if let (Some(bpm), Some(Node::Film(film))) = (bpm, doc.nodes.get_mut("film"))
            && let Some(tempo) = film.tempo.as_mut()
        {
            tempo.bpm_milli = bpm;
        }
        let tempo = matches!(doc.nodes.get("film"), Some(Node::Film(f)) if f.tempo.is_some());
        for (k, &(kind, a, b, n)) in edits.iter().enumerate() {
            let cause = Description::new("Bulanık kısıt").unwrap();
            let c = match kind {
                0 => Constraint::Order(OrderConstraint {
                    from: pick(a),
                    to: pick(b),
                    min_gap: Time::ms(n),
                    cause,
                }),
                1 => Constraint::Pin(Pin { anchor: pick(b), at_ms: n.abs(), cause }),
                2 if tempo => Constraint::Snap(Snap {
                    anchor: pick(b),
                    grid: if n % 2 == 0 { Grid::Bar } else { Grid::Beat },
                    shift: Time::ms(n / 30),
                    cause,
                }),
                _ => Constraint::Order(OrderConstraint {
                    from: pick(a),
                    to: pick(b),
                    min_gap: Time::beats(n / 1000, 1),
                    cause,
                }),
            };
            doc.constraints.insert(Id::new(format!("fuzz_{k}")).unwrap(), c);
        }
        if validate(&doc).is_empty() {
            check(&doc)?;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(300))]

    /// On random conflicts: every remedy option is a record the pipeline accepts, and once
    /// applied the reported cycle is gone.
    #[test]
    fn remedies_break_their_cycles(plan in plan(4, 6)) {
        let Some(doc) = plan.document() else { return Ok(()) };
        let Err(e) = solve(&doc) else { return Ok(()) };
        let Some(conflict) = e.conflict else { return Ok(()) };
        let mut born = Branch::new();
        prop_assert_eq!(born.submit(proposal(1, birth(&doc)), unsolved()), Outcome::Accepted(1));
        for option in conflict.remedies.iter().flat_map(|r| &r.options) {
            let mut branch = born.clone();
            let outcome = branch.submit(proposal(2, remedy_op(&doc, option)), unsolved());
            prop_assert_eq!(&outcome, &Outcome::Accepted(2), "{:?}", option);
            let after = branch.state().unwrap().document().unwrap();
            if let Err(again) = solve(&after)
                && let Some(other) = again.conflict
            {
                let edges = |c: &atelier_doc::Conflict| {
                    c.cycle.iter().map(|e| (e.from.clone(), e.to.clone(), e.bound_ms)).collect::<Vec<_>>()
                };
                prop_assert_ne!(edges(&other), edges(&conflict), "{:?}", option);
            }
        }
    }
}
