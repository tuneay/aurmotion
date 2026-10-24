//! The agent output schemas on disk: the fixtures parse as `AgentOutput`, re-encode to the
//! same bytes (so the committed files are canonical), and the plan against the measurement
//! gives the committed diff byte for byte. `packages/types/test/agent.test.mjs` validates
//! the same three files against the generated JSON Schema.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_doc::{encode_pretty, from_value, parse, to_value};
use atelier_perception::agent::{AgentOutput, MotionSpec, diff};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/agent");

fn read(name: &str) -> Vec<u8> {
    std::fs::read(format!("{DIR}/{name}")).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn spec(name: &str) -> MotionSpec {
    let bytes = read(name);
    let value = parse(&bytes).unwrap();
    let output: AgentOutput = from_value(&value).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(
        encode_pretty(&to_value(&output).unwrap()).as_bytes(),
        bytes,
        "{name} is not canonical"
    );
    match output {
        AgentOutput::MotionSpec(spec) => spec,
        other => panic!("{name}: {other:?}"),
    }
}

#[test]
fn the_plan_against_the_measurement_gives_the_committed_diff() {
    let critiques = diff(&spec("plan.json"), &spec("measurement.json"));
    let actual = encode_pretty(&to_value(&critiques).unwrap());
    let expected = String::from_utf8(read("diff.json")).unwrap();
    assert_eq!(actual, expected, "diff.json is stale");
}
