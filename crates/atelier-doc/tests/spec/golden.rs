//! Golden canonical bytes and state hashes of the examples (`spec/05` §1, `spec/04` §8).
//! The hashes are also written in `spec/05` §1 and `spec/ornekler/README.md`. A change here
//! is a change of the document format: it needs a new schema version or a new hash context.

use atelier_doc::{ActorKind, Branch, Outcome, StateHash, canonical_bytes, encode, parse};

use crate::common::{birth, example, hooks, proposal};

const GOLDEN: [(&str, &str); 5] = [
    (
        "01-tek-baslik",
        "46c3adfa046a1903aa735b28e1d897f3a761bd4f80a83e8f3871765692c6e60d",
    ),
    (
        "02-kart-basliktan-sonra",
        "fc959ba571e97c0a77898e3b50e62a99e599db060f25d559229a22dd53e54a9e",
    ),
    (
        "03-m2-0001-54-67",
        "6fb370bd07261235938e931cd2124d6c823c1031900b241a2895fdbbd1038b67",
    ),
    (
        "04-celiski",
        "5b3b9e657fa592c2139a0ec9905d0b875c2259afc7551705b78544c24a7815bf",
    ),
    (
        "05-elle-sabitleme",
        "54294d4ef9b580d68408227c8768dedc41b43462b58b02795e7f34610813bfcf",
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
