//! Golden canonical bytes and state hashes of the examples (`spec/05` §1, `spec/04` §8).
//! The hashes are also written in `spec/05` §1 and `spec/ornekler/README.md`. A change here
//! is a change of the document format: it needs a new schema version or a new hash context.

use atelier_doc::{ActorKind, Branch, Outcome, StateHash, canonical_bytes, encode, parse};

use crate::common::{birth, example, hooks, proposal};

const GOLDEN: [(&str, &str); 5] = [
    (
        "01-tek-baslik",
        "8aee74e9bd5363643c1fa751ca04f6240cd65570a2bd3472c747c249da1c441b",
    ),
    (
        "02-kart-basliktan-sonra",
        "10e8872318d56ff8f9894759e87c1fe9b01428e2a78076a0f12607692bce2e3c",
    ),
    (
        "03-m2-0001-54-67",
        "935124056e4c93d6144ee58b8f7b1728a770b66bb74cd3dc174b2561f42c8fc8",
    ),
    (
        "04-celiski",
        "da5153eaddb2cb30060031125d20be6ab631cd84cc7b4c69413812442e23abfb",
    ),
    (
        "05-elle-sabitleme",
        "3db9df3453f5c82ba7656c3941d7ab94bac4ec41540b4f6406c84e8c3ca05833",
    ),
];

fn golden_bytes(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/golden/{name}.canonical.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn canonical_bytes_and_hashes_are_pinned() {
    for (name, hash) in GOLDEN {
        let golden = golden_bytes(name);
        assert_eq!(
            canonical_bytes(&example(name)).unwrap(),
            golden,
            "{name}: canonical bytes"
        );
        assert_eq!(StateHash::of(&golden).to_hex(), hash, "{name}: state hash");
        // The golden bytes are a fixed point of parse and encode.
        assert_eq!(
            encode(&parse(&golden).unwrap()),
            golden,
            "{name}: not canonical"
        );
    }
}

#[test]
fn each_example_is_born_from_one_batch() {
    for (name, hash) in GOLDEN {
        let mut branch = Branch::new();
        let outcome = branch.submit(proposal(1, ActorKind::User, birth(&example(name))), hooks());
        assert_eq!(outcome, Outcome::Accepted(1), "{name}");
        let state = branch.state().unwrap();
        assert_eq!(state.canonical(), golden_bytes(name), "{name}");
        assert_eq!(state.hash().to_hex(), hash, "{name}");
    }
}
