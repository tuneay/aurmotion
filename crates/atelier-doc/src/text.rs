//! Text rules and identifier grammars (`spec/01` §3).

use unicode_normalization::is_nfc;
use unicode_properties::{GeneralCategory, UnicodeGeneralCategory};

use crate::error::Code;

/// The Unicode version schema 1 pins (`spec/01` §3.1).
pub const UNICODE_VERSION: (u64, u64, u64) = (16, 0, 0);

/// Rules every string in a document obeys, keys included (`spec/01` §3.1): no forbidden or
/// unassigned code point, NFC. U+000A passes here; only user-visible text may carry it, and
/// the typed layer enforces that.
///
/// # Errors
///
/// `forbidden_char` or `not_nfc`, with a detail.
pub fn check_text(s: &str) -> Result<(), (Code, String)> {
    for c in s.chars() {
        let forbidden = matches!(c, '\u{0}'..='\u{9}' | '\u{b}'..='\u{1f}' | '\u{7f}'..='\u{9f}')
            || c == '\u{2028}'
            || c == '\u{2029}';
        if forbidden {
            return Err((
                Code::ForbiddenChar,
                format!("U+{:04X} is not allowed", c as u32),
            ));
        }
        if c.general_category() == GeneralCategory::Unassigned {
            return Err((
                Code::ForbiddenChar,
                format!("U+{:04X} is unassigned in Unicode 16.0.0", c as u32),
            ));
        }
    }
    if !is_nfc(s) {
        return Err((Code::NotNfc, "text is not in NFC".into()));
    }
    Ok(())
}

/// The number of Unicode scalar values: the unit of text length (`spec/01` §3.1).
#[must_use]
pub fn scalar_count(s: &str) -> usize {
    s.chars().count()
}

fn id_rest(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'
}

/// `^[a-z][a-z0-9_]{0,63}$`
#[must_use]
pub fn is_id(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=64).contains(&b.len()) && b[0].is_ascii_lowercase() && b[1..].iter().all(|&c| id_rest(c))
}

/// `Id` parts joined by dots, 64 bytes at most: `spring.smooth`.
#[must_use]
pub fn is_token_id(s: &str) -> bool {
    s.len() <= 64 && s.split('.').all(is_id)
}

/// `^[a-z][a-z0-9_]{0,63}@[1-9][0-9]{0,8}$`: `text@1`.
#[must_use]
pub fn is_primitive_ref(s: &str) -> bool {
    let Some((name, version)) = s.split_once('@') else {
        return false;
    };
    let v = version.as_bytes();
    is_id(name) && (1..=9).contains(&v.len()) && v[0] != b'0' && v.iter().all(u8::is_ascii_digit)
}

/// `^[0-9a-z]{1,64}$`, the last character not `0`.
#[must_use]
pub fn is_order(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=64).contains(&b.len())
        && b.iter()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase())
        && b.last() != Some(&b'0')
}

fn lower_hex(b: &[u8]) -> bool {
    b.iter()
        .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c))
}

/// `^[0-9a-f]{64}$`
#[must_use]
pub fn is_hash(s: &str) -> bool {
    s.len() == 64 && lower_hex(s.as_bytes())
}

/// `^#[0-9a-f]{6}$`
#[must_use]
pub fn is_srgb(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 7 && b[0] == b'#' && lower_hex(&b[1..])
}

/// `^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$`: a BCP 47 language, an optional
/// script and an optional region, each in its one canonical case (`tr`, `sr-Latn`, `en-US`).
#[must_use]
pub fn is_language(s: &str) -> bool {
    let mut parts = s.split('-');
    let Some(lang) = parts.next() else {
        return false;
    };
    if !(2..=3).contains(&lang.len()) || !lang.bytes().all(|c| c.is_ascii_lowercase()) {
        return false;
    }
    let script = |p: &str| {
        let b = p.as_bytes();
        b.len() == 4 && b[0].is_ascii_uppercase() && b[1..].iter().all(u8::is_ascii_lowercase)
    };
    let region = |p: &str| {
        let b = p.as_bytes();
        (b.len() == 2 && b.iter().all(u8::is_ascii_uppercase))
            || (b.len() == 3 && b.iter().all(u8::is_ascii_digit))
    };
    let rest: Vec<&str> = parts.collect();
    match rest.as_slice() {
        [] => true,
        [a] => script(a) || region(a),
        [a, b] => script(a) && region(b),
        _ => false,
    }
}

/// `^[a-z0-9_.:@/-]{1,128}$`
#[must_use]
pub fn is_source(s: &str) -> bool {
    (1..=128).contains(&s.len())
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || b"_.:@/-".contains(&c))
}

/// Lowercase 8-4-4-4-12 hex (`spec/04` §1).
#[must_use]
pub fn is_uuid(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 36
        && b.iter().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                *c == b'-'
            } else {
                lower_hex(&[*c])
            }
        })
}

/// A path: 1–6 `/`-separated parts, each a `TokenId` (`spec/04` §3).
#[must_use]
pub fn is_path(s: &str) -> bool {
    let parts = s.split('/');
    parts.clone().count() <= 6 && parts.into_iter().all(is_token_id)
}

/// The two forms of an anchor (`spec/03` §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorParts<'a> {
    /// `<node>.start` or `<node>.end`.
    Node {
        /// The node id.
        node: &'a str,
        /// `true` for `.end`.
        end: bool,
    },
    /// `<node>.<motion>.start` or `<node>.<motion>.end`.
    Motion {
        /// The node id.
        node: &'a str,
        /// The motion name.
        motion: &'a str,
        /// `true` for `.end`.
        end: bool,
    },
}

/// Splits an anchor; `None` if it breaks the grammar. A motion may not be named `start` or
/// `end` (`spec/01` §3.2).
#[must_use]
pub fn anchor_parts(s: &str) -> Option<AnchorParts<'_>> {
    let parts: Vec<&str> = s.split('.').collect();
    let end = match parts.last() {
        Some(&"start") => false,
        Some(&"end") => true,
        _ => return None,
    };
    match parts.as_slice() {
        [node, _] if is_id(node) => Some(AnchorParts::Node { node, end }),
        [node, motion, _]
            if is_id(node) && is_id(motion) && !matches!(*motion, "start" | "end") =>
        {
            Some(AnchorParts::Motion { node, motion, end })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_tables_are_16_0_0() {
        assert_eq!(unicode_normalization::UNICODE_VERSION, (16, 0, 0));
        assert_eq!(unicode_properties::UNICODE_VERSION, UNICODE_VERSION);
    }

    #[test]
    fn text_rules() {
        assert!(check_text("Dokunulmayan piksel değişmez").is_ok());
        assert!(check_text("satır\nsonu").is_ok());
        assert_eq!(check_text("a\tb").unwrap_err().0, Code::ForbiddenChar);
        assert_eq!(check_text("\u{85}").unwrap_err().0, Code::ForbiddenChar);
        assert_eq!(check_text("\u{2029}").unwrap_err().0, Code::ForbiddenChar);
        assert_eq!(check_text("\u{fffe}").unwrap_err().0, Code::ForbiddenChar);
        // "I" + combining dot composes to "İ" (U+0130); lowercase "i" + U+0307 does not compose.
        assert_eq!(check_text("I\u{307}").unwrap_err().0, Code::NotNfc);
        assert!(check_text("i\u{307}").is_ok());
        assert!(check_text("\u{130}").is_ok());
        // Assigned in Unicode 16.0.0 (Garay, U+10D40), unassigned before it.
        assert!(check_text("\u{10d40}").is_ok());
        // U+1C89–U+1C8A were assigned in Unicode 16.0.0; U+1C8B is still unassigned there.
        assert!(check_text("\u{1c8a}").is_ok());
        assert_eq!(check_text("\u{1c8b}").unwrap_err().0, Code::ForbiddenChar);
        assert_eq!(scalar_count("değişmez"), 8);
    }

    #[test]
    fn grammars() {
        assert!(is_id("s17_words"));
        assert!(!is_id("17s"));
        assert!(!is_id("Title"));
        assert!(!is_id(&"a".repeat(65)));
        assert!(is_id(&"a".repeat(64)));
        assert!(is_token_id("spring.smooth"));
        assert!(!is_token_id("spring..smooth"));
        assert!(!is_token_id(".a"));
        assert!(!is_token_id(&format!("{}.b", "a".repeat(63))));
        assert!(is_primitive_ref("text@1"));
        assert!(is_primitive_ref("word_swap@123456789"));
        assert!(!is_primitive_ref("text@01"));
        assert!(!is_primitive_ref("text@1234567890"));
        assert!(!is_primitive_ref("text"));
        assert!(is_order("a"));
        assert!(is_order("a1"));
        assert!(!is_order("a0"));
        assert!(!is_order("A"));
        assert!(is_srgb("#f2efe8"));
        assert!(!is_srgb("#F2EFE8"));
        assert!(is_language("tr"));
        assert!(is_language("en-US"));
        assert!(is_language("sr-Latn"));
        assert!(is_language("sr-Latn-RS"));
        assert!(is_language("es-419"));
        assert!(!is_language("TR"));
        assert!(!is_language("tr-tr"));
        assert!(!is_language("en-us"));
        assert!(!is_language("sr-latn"));
        assert!(!is_language("en-US-Latn"));
        assert!(!is_language("t"));
        assert!(!is_language("turk"));
        assert!(!is_language("tr-"));
        assert!(!is_language(""));
        assert!(is_source("atelier.motion@1"));
        assert!(is_source("brand:kit@2"));
        assert!(!is_source("Brand"));
        assert!(is_uuid("0192e4c8-7a10-7cc0-8000-000000000001"));
        assert!(!is_uuid("0192E4C8-7a10-7cc0-8000-000000000001"));
        assert!(is_path("tokens/spring.smooth"));
        assert!(is_path("nodes/card/motions/enter/props/style"));
        assert!(!is_path("nodes/card/motions/enter/props/style/x"));
        assert!(!is_path("nodes//card"));
        assert!(!is_path(""));
    }

    #[test]
    fn anchors() {
        assert_eq!(
            anchor_parts("film.end"),
            Some(AnchorParts::Node {
                node: "film",
                end: true
            })
        );
        assert_eq!(
            anchor_parts("title.enter.start"),
            Some(AnchorParts::Motion {
                node: "title",
                motion: "enter",
                end: false
            })
        );
        assert_eq!(anchor_parts("title.start.end"), None);
        assert_eq!(anchor_parts("title.middle"), None);
        assert_eq!(anchor_parts("a.b.c.start"), None);
        assert_eq!(anchor_parts("start"), None);
    }
}
