//! The roundtrip's Rust half (ADR 0059). `packages/sdk/examples/out/` holds the batches the
//! example scripts compile to (`pnpm --filter @atelier/sdk build`; the TypeScript tests fail when
//! they are stale). This side runs them through the engine's full accept pipeline: 01, 02, 03
//! and 05 build the golden documents bit for bit (`crates/atelier-doc/tests/golden/`), and 04's
//! outcome is the committed rejection `04-celiski.rejection.json` byte for byte. No GPU.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers run outside #[test] fns; a panic is a test failure"
)]

use atelier_doc::{
    Actor, ActorKind, Hlc, Op, Proposal, Source, StateHash, Uuid, Value, encode_pretty, from_value,
    parse,
};
use atelier_engine::apply::birth;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

fn read(path: &str) -> Vec<u8> {
    std::fs::read(format!("{ROOT}/{path}")).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The committed batch of an example, typed as the pipeline reads it.
fn committed_batch(name: &str) -> Op {
    let bytes = read(&format!("packages/sdk/examples/out/{name}.batch.json"));
    from_value(&parse(&bytes).unwrap()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The envelope `packages/sdk/examples/index.ts` uses: the same ids and clock, so the committed
/// rejection names the same `op_id`.
fn proposal(op: Op) -> Proposal {
    Proposal {
        op_id: Uuid::new("0192e4c8-0000-7000-8000-000000000001").unwrap(),
        document_id: Uuid::new("0192e4c8-0000-7000-8000-00000000d0c0").unwrap(),
        branch_id: Uuid::new("0192e4c8-0000-7000-8000-0000000b0001").unwrap(),
        parent_seq: 0,
        actor: Actor {
            kind: ActorKind::User,
            id: Source::new("user_1").unwrap(),
        },
        hlc: Hlc {
            ms: 1_761_264_000_000,
            counter: 0,
        },
        schema_ver: 1,
        op,
    }
}

#[test]
fn committed_batches_build_the_golden_documents() {
    for name in [
        "01-tek-baslik",
        "02-kart-basliktan-sonra",
        "03-m2-0001-54-67",
        "05-elle-sabitleme",
    ] {
        let outcome = birth(&proposal(committed_batch(name))).unwrap();
        let accepted = outcome
            .get("accepted")
            .unwrap_or_else(|| panic!("{name}: not accepted:\n{}", encode_pretty(&outcome)));
        let canonical = accepted.get("canonical").and_then(Value::as_str).unwrap();
        let golden = read(&format!(
            "crates/atelier-doc/tests/golden/{name}.canonical.json"
        ));
        assert!(
            canonical.as_bytes() == golden.as_slice(),
            "{name}: the canonical bytes differ from the golden file"
        );
        assert_eq!(
            accepted.get("hash").and_then(Value::as_str).unwrap(),
            StateHash::of(&golden).to_hex(),
            "{name}: state hash"
        );
    }
}

#[test]
fn the_conflict_outcome_is_the_committed_one() {
    let outcome = birth(&proposal(committed_batch("04-celiski"))).unwrap();
    let committed = read("packages/sdk/examples/out/04-celiski.rejection.json");
    assert!(
        encode_pretty(&outcome).as_bytes() == committed.as_slice(),
        "04: the outcome differs from the committed rejection; regenerate it with \
         `node packages/sdk/scripts/apply.ts packages/sdk/examples/04-celiski.ts --out \
         packages/sdk/examples/out/04-celiski.rejection.json`"
    );
    // And it is the report of `spec/ornekler/README.md` §04.
    let conflict = outcome
        .get("rejected")
        .and_then(|r| r.get("conflict"))
        .unwrap();
    let Some(Value::Array(cycle)) = conflict.get("cycle") else {
        panic!("a cycle");
    };
    assert_eq!(cycle.len(), 8);
    assert_eq!(
        conflict.get("excess_ms"),
        Some(&parse(br#"{"num":200,"den":1}"#).unwrap())
    );
}
