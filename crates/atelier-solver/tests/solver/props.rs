//! Property tests: a solution is determined by the document alone and satisfies every rule.

use atelier_doc::{canonical_bytes, parse_document};
use atelier_solver::solve;
use proptest::prelude::*;

use crate::films::plan;
use crate::oracle::{coded, holds};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn the_document_alone_decides(plan in plan(4, 6)) {
        let Some(doc) = plan.document() else { return Ok(()) };
        let once = solve(&doc);
        prop_assert_eq!(&solve(&doc), &once);
        let again = parse_document(&canonical_bytes(&doc).unwrap()).unwrap();
        prop_assert_eq!(&solve(&again), &once);
        match &once {
            Ok(sol) => prop_assert_eq!(holds(&doc, sol), Ok(())),
            Err(e) => prop_assert_eq!(coded(e), Ok(())),
        }
    }
}
