//! Golden canonical bytes and state hashes of the examples (`spec/05` §1, `spec/04` §8), and
//! of the schema 1 → 2 migration (`spec/05` §3.4). The hashes are also written in `spec/05` §1
//! and `spec/ornekler/README.md`. A change here is a change of the document format: it needs a
//! new schema version or a new hash context.

use atelier_doc::{
    ActorKind, Branch, Code, MigrateSchema, Op, Outcome, StateHash, canonical_bytes, encode,
    migrate_proposal, parse, replay, verify_table,
};

use crate::common::{birth, birth_proposal, example, hooks, proposal, set};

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

/// The schema 2 examples (`spec/ornekler/` 06 and 07).
const GOLDEN_2: [(&str, &str); 2] = [
    (
        "06-veri-tablosu",
        "6f6dcd66a19908c0972de60e23091158dbb8eef60a033f2953539fb2bc44dd19",
    ),
    (
        "07-uzamsal",
        "527c65e72ac505b92e7fe66468fffc0fa827f091eac192c8485852e22b86d2aa",
    ),
];

/// The five schema 1 examples after `migrate_schema` 1 → 2: the same bytes but `"schema":2`.
const MIGRATED: [(&str, &str); 5] = [
    (
        "01-tek-baslik",
        "5bea752096f1f334d7dc7abae23311f6e019d78490a15392100fa7082b7344ae",
    ),
    (
        "02-kart-basliktan-sonra",
        "8f5e274f69e42cca57bdd1db4e88f503ba3814a4aab734c6148bed1249eced78",
    ),
    (
        "03-m2-0001-54-67",
        "57379d53d8e3edcbb6d5a4b42eb789c54da01f168f8dffd97abb80f99da60441",
    ),
    (
        "04-celiski",
        "32750bc889c9cf713afe7023171422a931bf2d32af36486ee04deec272e2f997",
    ),
    (
        "05-elle-sabitleme",
        "72c4c1541bb08c487284c4d327890b1764f8e64d2d2546a7ea7cbdee3fcef87b",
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

fn migrated_bytes(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/golden/sema-2/{name}.canonical.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

#[test]
fn schema_2_examples_are_pinned_and_born_from_one_batch() {
    for (name, hash) in GOLDEN_2 {
        let golden = golden_bytes(name);
        let doc = example(name);
        assert_eq!(doc.schema, 2, "{name}");
        assert_eq!(
            canonical_bytes(&doc).unwrap(),
            golden,
            "{name}: canonical bytes"
        );
        assert_eq!(StateHash::of(&golden).to_hex(), hash, "{name}: state hash");
        assert_eq!(
            encode(&parse(&golden).unwrap()),
            golden,
            "{name}: not canonical"
        );
        let mut branch = Branch::new();
        let outcome = branch.submit(birth_proposal(1, ActorKind::User, &doc), hooks());
        assert_eq!(outcome, Outcome::Accepted(1), "{name}");
        assert_eq!(branch.state().unwrap().canonical(), golden, "{name}");
    }
}

#[test]
fn the_data_example_names_its_table_by_hash() {
    let doc = example("06-veri-tablosu");
    let path = format!(
        "{}/../../spec/ornekler/tablolar/06-dither-bantlari.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap();
    let table = verify_table(&doc.assets["dither_bands"], &bytes).unwrap();
    // ADR 0069's measurement: visible bands on the 640×64×3 ramp, and the brand ΔE.
    let bands: Vec<_> = table.rows.iter().map(|r| r[1].clone()).collect();
    assert_eq!(
        bands,
        [4992, 142, 0].map(atelier_doc::Cell::Number).to_vec()
    );
}

/// `migrate_schema` 1 → 2 turns each schema 1 example into its schema 2 bytes; only the
/// version byte changes, and the document still solves the same (`spec/05` §3.4).
#[test]
fn every_schema_1_example_migrates_to_its_golden_bytes() {
    for (name, hash) in MIGRATED {
        let mut branch = Branch::new();
        branch.submit(proposal(1, ActorKind::User, birth(&example(name))), hooks());
        let migrate = Op::MigrateSchema(MigrateSchema { from: 1, to: 2 });
        assert_eq!(
            branch.submit(proposal(2, ActorKind::System, migrate.clone()), hooks()),
            Outcome::Accepted(2),
            "{name}"
        );
        let state = branch.state().unwrap();
        let expected = migrated_bytes(name);
        assert_eq!(state.canonical(), expected, "{name}");
        assert_eq!(state.hash().to_hex(), hash, "{name}");
        let v1 = String::from_utf8(golden_bytes(name)).unwrap();
        assert_eq!(
            v1.replacen(r#""schema":1"#, r#""schema":2"#, 1)
                .into_bytes(),
            expected,
            "{name}: only the version changes"
        );
        // After the migration, records are schema 2; a schema 1 record is refused.
        let edit = |n, ver| {
            let mut p = proposal(
                n,
                ActorKind::User,
                set(
                    "locks/l",
                    parse(r#"{"path":"nodes","cause":"Onaylı"}"#.as_bytes()).unwrap(),
                ),
            );
            p.schema_ver = ver;
            p
        };
        match branch.submit(edit(3, 1), hooks()) {
            Outcome::Rejected(r) => assert_eq!(r.code, Code::SchemaVersion, "{name}"),
            other @ Outcome::Accepted(_) => panic!("{name}: {other:?}"),
        }
        assert_eq!(
            branch.submit(edit(4, 2), hooks()),
            Outcome::Accepted(3),
            "{name}"
        );
        // A second migration finds nothing published.
        match branch.submit(proposal(5, ActorKind::System, migrate), hooks()) {
            Outcome::Rejected(r) => assert_eq!(r.code, Code::SchemaVersion, "{name}"),
            other @ Outcome::Accepted(_) => panic!("{name}: {other:?}"),
        }
        // Replay applies the migration record with the same function.
        let again = replay(None, branch.records(), hooks()).unwrap();
        assert_eq!(
            again.state().unwrap().hash(),
            branch.state().unwrap().hash(),
            "{name}"
        );
    }
}

/// The record migration (`spec/05` §3.4): a pending schema 1 record becomes the same record at
/// schema 2 and lands on the migrated document as it would have on the old one.
#[test]
fn pending_records_migrate() {
    let mut old = Branch::new();
    old.submit(
        proposal(
            1,
            ActorKind::User,
            birth(&example("02-kart-basliktan-sonra")),
        ),
        hooks(),
    );
    let mut new = old.clone();
    new.submit(
        proposal(
            2,
            ActorKind::System,
            Op::MigrateSchema(MigrateSchema { from: 1, to: 2 }),
        ),
        hooks(),
    );
    let pending = proposal(
        3,
        ActorKind::User,
        set("nodes/card/props/x", parse(br#"{"px":900}"#).unwrap()),
    );
    let carried = migrate_proposal(&pending).unwrap();
    assert_eq!(carried.schema_ver, 2);
    assert_eq!(carried.op, pending.op);
    assert_eq!(old.submit(pending, hooks()), Outcome::Accepted(2));
    assert_eq!(new.submit(carried, hooks()), Outcome::Accepted(3));
    let (a, b) = (old.state().unwrap(), new.state().unwrap());
    let v1 = String::from_utf8(a.canonical().to_vec()).unwrap();
    assert_eq!(
        v1.replacen(r#""schema":1"#, r#""schema":2"#, 1).as_bytes(),
        b.canonical()
    );
    // A migration record is not carried over; a schema 2 record has nowhere to go.
    let migrate = proposal(
        4,
        ActorKind::System,
        Op::MigrateSchema(MigrateSchema { from: 1, to: 2 }),
    );
    assert_eq!(
        migrate_proposal(&migrate).unwrap_err().code,
        Code::SchemaVersion
    );
    let mut at_two = proposal(
        5,
        ActorKind::User,
        set(
            "locks/l",
            parse(r#"{"path":"nodes","cause":"Onaylı"}"#.as_bytes()).unwrap(),
        ),
    );
    at_two.schema_ver = 2;
    assert_eq!(
        migrate_proposal(&at_two).unwrap_err().code,
        Code::SchemaVersion
    );
}
