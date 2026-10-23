//! The solver in the accept pipeline (`spec/04` §4 step 5, `spec/03` §7.7).

use atelier_doc::{Branch, Code, Outcome, Value, to_value};

use crate::common::{birth, example, hooks, proposal, set};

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
