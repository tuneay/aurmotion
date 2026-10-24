//! The engine's motion library, `atelier.motion@N` (`spec/02` §7): the tokens a document
//! copies, value for value, `source` included.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use atelier_doc::{Issue, Token, TokenId, Value, from_value, parse};
use serde::Deserialize;

/// Every published version, oldest first. A published file never changes; a change is a new
/// version.
const VERSIONS: &[(u32, &str)] = &[(1, include_str!("../library/atelier.motion@1.json"))];

/// The `source` prefix of a library token: `atelier.motion@<N>`.
pub const LIBRARY: &str = "atelier.motion";

/// One version of the motion library.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Library {
    /// `atelier.motion@<N>`; every token's `source` is this.
    pub source: String,
    /// The tokens, by id.
    pub tokens: BTreeMap<TokenId, Token>,
}

impl Library {
    /// A token by id.
    #[must_use]
    pub fn token(&self, id: &str) -> Option<&Token> {
        self.tokens.get(id)
    }
}

/// Reads and checks one library file.
///
/// # Errors
///
/// A parse or typing error, or a token whose `source` is not the library's.
pub fn read_library(version: u32, bytes: &str) -> Result<Library, Issue> {
    let value: Value = parse(bytes.as_bytes())?;
    let library: Library = from_value(&value)?;
    let source = format!("{LIBRARY}@{version}");
    if library.source != source {
        return Err(Issue::new(
            atelier_doc::Code::Range,
            "source",
            format!("the file of version {version} says `{}`", library.source),
        ));
    }
    for (id, token) in &library.tokens {
        if token.source().as_str() != source {
            return Err(Issue::new(
                atelier_doc::Code::Range,
                format!("tokens/{id}/source"),
                format!("a library token's source is `{source}`"),
            ));
        }
    }
    Ok(library)
}

static LIBRARIES: LazyLock<BTreeMap<u32, Library>> = LazyLock::new(|| {
    VERSIONS
        .iter()
        .map(|&(version, bytes)| {
            let library = read_library(version, bytes)
                .unwrap_or_else(|issue| panic!("atelier.motion@{version} is broken: {issue:?}"));
            (version, library)
        })
        .collect()
});

/// A published version of the library.
#[must_use]
pub fn library(version: u32) -> Option<&'static Library> {
    LIBRARIES.get(&version)
}

/// The published versions.
pub fn versions() -> impl Iterator<Item = u32> {
    VERSIONS.iter().map(|&(v, _)| v)
}

/// The library version a token `source` claims: `Some(Some(n))` for `atelier.motion@<n>`,
/// `Some(None)` for a malformed claim on the library (`atelier.motion`, `atelier.motion@x`),
/// `None` for any other source.
#[must_use]
pub fn claimed_version(source: &str) -> Option<Option<u32>> {
    let rest = source.strip_prefix(LIBRARY)?;
    if rest.is_empty() || rest.starts_with('@') || rest.starts_with('.') {
        let n = rest
            .strip_prefix('@')
            .filter(|n| !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|n| n.parse().ok());
        return Some(n);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_version_reads() {
        for (version, bytes) in VERSIONS {
            assert!(read_library(*version, bytes).is_ok(), "version {version}");
        }
        assert_eq!(versions().collect::<Vec<_>>(), [1]);
        assert!(library(1).unwrap().token("spring.smooth").is_some());
        assert!(library(2).is_none());
    }

    #[test]
    fn claims() {
        assert_eq!(claimed_version("atelier.motion@1"), Some(Some(1)));
        assert_eq!(claimed_version("atelier.motion@12"), Some(Some(12)));
        assert_eq!(claimed_version("atelier.motion@01"), Some(None));
        assert_eq!(claimed_version("atelier.motion@"), Some(None));
        assert_eq!(claimed_version("atelier.motion"), Some(None));
        assert_eq!(claimed_version("atelier.motion.v1"), Some(None));
        assert_eq!(claimed_version("atelier.motions@1"), None);
        assert_eq!(claimed_version("document"), None);
        assert_eq!(claimed_version("brand:kit@1"), None);
    }

    #[test]
    fn a_token_from_elsewhere_is_refused() {
        let bad = r#"{"source":"atelier.motion@1","tokens":{"spring.smooth":{"kind":"spring","duration_ms":500,"bounce_milli":0,"source":"document"}}}"#;
        assert!(read_library(1, bad).is_err());
        assert!(read_library(2, VERSIONS[0].1).is_err());
    }
}
