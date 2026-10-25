//! The solver in the accept pipeline (`spec/04` §4 step 5, `spec/03` §7.7).

use atelier_doc::{Branch, Code, Outcome, Value, to_value};

use crate::common::{birth, example, hooks, proposal, proposal_at, set};

#[test]
fn solvable_examples_are_accepted() {
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
    ] {
        let mut branch = Branch::new();
        let outcome = branch.submit(proposal(1, birth(&example(name))), hooks());
        assert_eq!(outcome, Outcome::Accepted(1), "{name}");
    }
}

#[test]
fn a_conflict_is_rejected_with_its_report() {
    let mut branch = Branch::new();
    let Outcome::Rejected(rejection) =
        branch.submit(proposal(1, birth(&example("04-celiski"))), hooks())
    else {
        panic!("04 must not be accepted");
    };
    assert_eq!(rejection.code, Code::Infeasible);
    let conflict = rejection.conflict.as_ref().unwrap();
    assert_eq!(conflict.cycle.len(), 8);
    assert!(branch.state().is_none(), "nothing was logged");
    // The report travels as I-JSON.
    let value = to_value(&rejection).unwrap();
    assert_eq!(
        value.get("conflict").and_then(|c| c.get("code")),
        Some(&Value::String("infeasible".into()))
    );
}

#[test]
fn an_edit_that_breaks_the_film_is_rejected_and_the_state_stays() {
    let mut branch = Branch::new();
    let doc = example("02-kart-basliktan-sonra");
    assert_eq!(
        branch.submit(proposal(1, birth(&doc)), hooks()),
        Outcome::Accepted(1)
    );
    let before = branch.state().unwrap().hash();
    // 02 → 04: the second scene to four beats.
    let four =
        atelier_doc::parse(br#"{"mode": "fixed", "duration": {"beats": 4, "div": 1}}"#).unwrap();
    let Outcome::Rejected(rejection) =
        branch.submit(proposal(2, set("nodes/s2/timing", four)), hooks())
    else {
        panic!("the edit must be rejected");
    };
    assert_eq!(rejection.code, Code::Infeasible);
    assert_eq!(rejection.conflict.unwrap().excess_ms.num, 200);
    assert_eq!(branch.state().unwrap().hash(), before);
}

#[test]
fn schema_2_examples_are_accepted_with_the_real_contracts() {
    for name in ["06-veri-tablosu", "07-uzamsal"] {
        let mut branch = Branch::new();
        let outcome = branch.submit(proposal_at(2, 1, birth(&example(name))), hooks());
        assert_eq!(outcome, Outcome::Accepted(1), "{name}");
    }
}

/// Example 08's camera and depth pass the pipeline with the real contracts and solver; a cut
/// edited onto its arrival's other side is refused with the keyframe's code.
#[test]
fn the_schema_3_example_is_accepted_with_the_real_contracts() {
    let mut branch = Branch::new();
    let outcome = branch.submit(proposal_at(3, 1, birth(&example("08-kamera"))), hooks());
    assert_eq!(outcome, Outcome::Accepted(1));
    let early = atelier_doc::parse(br#"{"anchor":"s1.start","offset":{"ms":1000}}"#).unwrap();
    let Outcome::Rejected(rejection) = branch.submit(
        proposal_at(3, 2, set("nodes/film/camera/keyframes/x_into/at", early)),
        hooks(),
    ) else {
        panic!("the edit must be rejected");
    };
    assert_eq!(rejection.code, Code::KeyframeOrder);
}

/// A spatial edit that cannot hold is rejected with its report in `space_conflict`; the time
/// report stays empty (`spec/03` §10.6).
#[test]
fn a_spatial_conflict_is_rejected_with_its_report() {
    let mut branch = Branch::new();
    assert_eq!(
        branch.submit(proposal_at(2, 1, birth(&example("07-uzamsal"))), hooks()),
        Outcome::Accepted(1)
    );
    let before = branch.state().unwrap().hash();
    let far = atelier_doc::parse(br#"{"px": 1900}"#).unwrap();
    let Outcome::Rejected(rejection) =
        branch.submit(proposal_at(2, 2, set("nodes/label/props/x", far)), hooks())
    else {
        panic!("the edit must be rejected");
    };
    assert_eq!(rejection.code, Code::SpaceInfeasible);
    assert!(rejection.conflict.is_none());
    assert_eq!(rejection.space_conflict.as_ref().unwrap().excess_px.num, 76);
    assert_eq!(branch.state().unwrap().hash(), before);
    let value = to_value(&rejection).unwrap();
    assert!(
        value
            .get("space_conflict")
            .and_then(|c| c.get("cycle"))
            .is_some()
    );
}

/// The migration record is solved like any other: every solvable schema 1 example stays
/// solvable as schema 2, with the same anchors (`spec/05` §3.4).
#[test]
fn migrated_examples_solve_the_same() {
    use atelier_doc::{ActorKind, MigrateSchema, Op};
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
    ] {
        let doc = example(name);
        let mut branch = Branch::new();
        branch.submit(proposal(1, birth(&doc)), hooks());
        let mut migrate = proposal(2, Op::MigrateSchema(MigrateSchema { from: 1, to: 2 }));
        migrate.actor.kind = ActorKind::System;
        assert_eq!(
            branch.submit(migrate, hooks()),
            Outcome::Accepted(2),
            "{name}"
        );
        let after = branch.state().unwrap().document().unwrap();
        assert_eq!(after.schema, 2);
        let (a, b) = (
            atelier_solver::solve(&doc).unwrap(),
            atelier_solver::solve(&after).unwrap(),
        );
        assert!(a.anchors().eq(b.anchors()), "{name}");
    }
}
