//! The published code-backed primitives: every module pinned and loadable; `burst@1` as its
//! contract says.

use atelier_code::{CodeCode, verify};
use atelier_motion::{Behavior, contracts};

#[test]
fn every_code_backed_primitive_verifies() {
    let mut seen = 0;
    for (id, contract) in contracts() {
        if matches!(contract.behavior, Behavior::Code(_)) {
            if let Err(e) = verify(contract) {
                panic!("{id}: {e}");
            }
            seen += 1;
        }
    }
    assert!(seen >= 1, "no code-backed primitive is published");
}

/// Changed bytes are refused: a contract that pins other bytes than the file's.
#[test]
fn changed_code_is_refused_until_it_is_a_new_version() {
    let mut contract = atelier_motion::contract("burst@1").unwrap().clone();
    let Behavior::Code(code) = &mut contract.behavior else {
        panic!("code-backed");
    };
    let js = code.modules[0].compiled.as_mut().unwrap();
    js.hash = atelier_doc::ContentHash::new("0".repeat(64)).unwrap();
    assert_eq!(verify(&contract).unwrap_err().code, CodeCode::ModuleHash);
}
