//! The agent output schemas on disk: the fixtures parse as `AgentOutput`, re-encode to the
//! same bytes (so the committed files are canonical), and the plan against the measurement
//! gives the committed diff byte for byte. The shot list and the look pass their gates, and
//! each rule of a gate refuses the fixture broken in that one way. `packages/types/test/agent.test.mjs` validates
//! the same three files against the generated JSON Schema.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_doc::{Description, Id, TokenId, encode_pretty, from_value, parse, to_value};
use atelier_perception::agent::{
    AgentOutput, Look, LookError, MotionSpec, ShotList, ShotListError, SpecKind, diff,
};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/agent");

fn read(name: &str) -> Vec<u8> {
    std::fs::read(format!("{DIR}/{name}")).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// A fixture as an agent output; it must be canonical.
fn output(name: &str) -> AgentOutput {
    let bytes = read(name);
    let value = parse(&bytes).unwrap();
    let output: AgentOutput = from_value(&value).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(
        encode_pretty(&to_value(&output).unwrap()).as_bytes(),
        bytes,
        "{name} is not canonical"
    );
    output
}

fn spec(name: &str) -> MotionSpec {
    match output(name) {
        AgentOutput::MotionSpec(spec) => spec,
        other => panic!("{name}: {other:?}"),
    }
}

fn shot_list() -> ShotList {
    match output("shot-list.json") {
        AgentOutput::ShotList(list) => list,
        other => panic!("{other:?}"),
    }
}

fn look() -> Look {
    match output("look.json") {
        AgentOutput::Look(look) => look,
        other => panic!("{other:?}"),
    }
}

fn id(s: &str) -> Id {
    Id::new(s).unwrap()
}

#[test]
fn the_plan_against_the_measurement_gives_the_committed_diff() {
    let critiques = diff(&spec("plan.json"), &spec("measurement.json"));
    let actual = encode_pretty(&to_value(&critiques).unwrap());
    let expected = String::from_utf8(read("diff.json")).unwrap();
    assert_eq!(actual, expected, "diff.json is stale");
}

#[test]
fn the_submission_and_the_swap_answer_are_canonical_agent_outputs() {
    assert!(matches!(
        output("submission.json"),
        AgentOutput::Submission(_)
    ));
    assert!(matches!(
        output("swap-answer.json"),
        AgentOutput::SwapAnswer(_)
    ));
}

#[test]
fn the_shot_list_passes_its_gate_and_each_rule_refuses_its_break() {
    let list = shot_list();
    assert_eq!(list.check(), Ok(()));

    let mut broken = list.clone();
    broken.shots.clear();
    assert_eq!(broken.check(), Err(ShotListError::Empty));

    let mut broken = list.clone();
    broken.shots[1].id = id("s1");
    broken.shots[1].plan.shot = id("s1");
    assert_eq!(broken.check(), Err(ShotListError::DuplicateId(id("s1"))));

    let mut broken = list.clone();
    broken.shots[1].bond_in = None;
    assert_eq!(broken.check(), Err(ShotListError::Unbonded(id("s2"))));

    let mut broken = list.clone();
    broken.shots[0].bond_in = Some(Description::new("bir bağ").unwrap());
    assert_eq!(
        broken.check(),
        Err(ShotListError::BondBeforeFirst(id("s1")))
    );

    let mut broken = list.clone();
    broken.shots[0].copy[0] =
        Description::new("Zamanı kurallar her zaman tek başına belirler").unwrap();
    assert_eq!(
        broken.check(),
        Err(ShotListError::Wordy {
            shot: id("s1"),
            words: 7
        })
    );

    let mut broken = list.clone();
    broken.shots[0].plan.kind = SpecKind::Measurement;
    assert_eq!(broken.check(), Err(ShotListError::Plan(id("s1"))));

    let mut broken = list;
    broken.shots[1].plan.shot = id("s1");
    assert_eq!(broken.check(), Err(ShotListError::Plan(id("s2"))));
}

#[test]
fn the_look_passes_its_gate_and_each_rule_refuses_its_break() {
    let look = look();
    assert_eq!(look.check(), Ok(()));

    let mut broken = look.clone();
    let spring: atelier_doc::Token = from_value(
        &parse(br#"{"kind":"spring","source":"document","duration_ms":500,"bounce_milli":0}"#)
            .unwrap(),
    )
    .unwrap();
    broken.tokens[0].token = spring;
    assert_eq!(
        broken.check(),
        Err(LookError::Curve(TokenId::new("color.paper").unwrap()))
    );

    let mut broken = look.clone();
    broken.tokens[1].name = TokenId::new("color.paper").unwrap();
    assert_eq!(
        broken.check(),
        Err(LookError::DuplicateToken(
            TokenId::new("color.paper").unwrap()
        ))
    );

    let mut broken = look.clone();
    let asset = broken.assets[0].clone();
    broken.assets.push(asset);
    assert_eq!(
        broken.check(),
        Err(LookError::DuplicateAsset(id("font_display")))
    );

    let mut broken = look;
    broken.identity.breath_ms.max_ms = 100;
    assert_eq!(broken.check(), Err(LookError::Span("identity.breath_ms")));
}
