//! Document linters: findings on an accepted document that the accept pipeline does not
//! reject (ADR 0028). A3.2 adds the L1 package beside these.

use atelier_doc::{Document, Token};
use atelier_motion::{claimed_version, library};

/// How serious a finding is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Shown, does not block.
    Warning,
    /// The output is not shown to the user (FELSEFE, zero-tolerance list).
    Error,
}

/// One finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The rule: a code of the research's rule table (`HRK-10`) or of the spec
    /// (`library_token`, `spec/02` §7).
    pub rule: &'static str,
    /// How serious.
    pub level: Level,
    /// Where, as a document path.
    pub path: String,
    /// What, with numbers.
    pub detail: String,
}

/// The frameworks' default spring in Apple's model (HRK-10): Remotion's `spring()` and Core
/// Animation both use m = 1, k = 100, c = 10, which is T = 2π/√k = 628 ms and
/// b = 1 − c/(2√k) = 500‰. A test derives these from k and c.
pub const FRAMEWORK_SPRING: (i64, i64) = (628, 500);

/// Every finding of the rules here, in path order.
#[must_use]
pub fn lint(doc: &Document) -> Vec<Finding> {
    let mut out = Vec::new();
    for (id, token) in &doc.tokens {
        let path = format!("tokens/{id}");
        if let Token::Spring(s) = token
            && (s.duration_ms, s.bounce_milli) == FRAMEWORK_SPRING
        {
            out.push(Finding {
                rule: "HRK-10",
                level: Level::Error,
                path: path.clone(),
                detail: format!(
                    "T {} ms, b {}‰ is the frameworks' default spring (m 1, k 100, c 10); \
                     choose a library token",
                    s.duration_ms, s.bounce_milli
                ),
            });
        }
        if let Some(finding) = library_token(id.as_str(), token, &path) {
            out.push(finding);
        }
    }
    out
}

/// A token that claims the motion library must be the library's, value for value
/// (`spec/02` §7).
fn library_token(id: &str, token: &Token, path: &str) -> Option<Finding> {
    let source = token.source().as_str();
    let finding = |detail: String| Finding {
        rule: "library_token",
        level: Level::Error,
        path: format!("{path}/source"),
        detail,
    };
    let Some(version) = claimed_version(source)? else {
        return Some(finding(format!(
            "`{source}` is not a library version; write `atelier.motion@<N>`"
        )));
    };
    let Some(library) = library(version) else {
        return Some(finding(format!("`{source}` is not published")));
    };
    match library.token(id) {
        None => Some(finding(format!("`{source}` has no token `{id}`"))),
        Some(published) if published != token => Some(Finding {
            path: path.to_owned(),
            ..finding(format!(
                "`{id}` differs from `{source}`: the library has {published:?}"
            ))
        }),
        Some(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    #[test]
    fn the_framework_spring_is_derived_from_k_and_c() {
        let (k, c) = (100.0_f64, 10.0_f64);
        let t_ms = 2.0 * PI / k.sqrt() * 1000.0;
        let b = 1.0 - c / (2.0 * k.sqrt());
        assert_eq!(t_ms.round(), 628.0);
        assert!((b * 1000.0 - 500.0).abs() < 1e-9);
        assert_eq!(FRAMEWORK_SPRING, (628, 500));
    }
}
