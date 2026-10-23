//! The example documents parse and pass the structural rules.

use atelier_doc::{Issues, validate};

use crate::common::{EXAMPLES, example};

#[test]
fn every_example_is_valid() {
    for name in EXAMPLES {
        let doc = example(name);
        if let Some(issues) = Issues::collect(validate(&doc)) {
            panic!("{name}: {issues}");
        }
    }
}
