//! Identifiers, formatted strings and text fields (`spec/01` §3). Each type can only hold a
//! value that obeys its grammar; reading a wrong one is `syntax_id`.
//!
//! The JSON Schema patterns are for the brain's formal check (ADR 0016); the functions in
//! [`crate::text`] are the authority.

use std::borrow::Borrow;
use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::de::coded;
use crate::error::{Code, Issue};
use crate::text;

macro_rules! grammar_type {
    ($(#[$doc:meta])* $name:ident, $what:literal, $check:path, $pattern:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
        #[serde(transparent)]
        pub struct $name(#[schemars(pattern($pattern))] String);

        impl $name {
            /// Checks the grammar.
            ///
            /// # Errors
            ///
            /// `syntax_id` if `s` breaks the grammar.
            pub fn new(s: impl Into<String>) -> Result<$name, Issue> {
                let s = s.into();
                if $check(&s) {
                    Ok($name(s))
                } else {
                    Err(Issue::new(Code::SyntaxId, "", format!("`{s}` is not a valid {}", $what)))
                }
            }

            /// The string.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$name, D::Error> {
                let s = String::deserialize(deserializer)?;
                if $check(&s) {
                    Ok($name(s))
                } else {
                    Err(coded(Code::SyntaxId, format_args!("`{s}` is not a valid {}", $what)))
                }
            }
        }

        impl Borrow<str> for $name {
            fn borrow(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

grammar_type!(
    /// A node, constraint, motion, keyframe, asset, lock or property name; an enum value.
    Id, "id", text::is_id, "^[a-z][a-z0-9_]{0,63}$"
);
grammar_type!(
    /// `Id` parts joined by dots: `spring.smooth`.
    TokenId, "token id", text::is_token_id,
    r"^(?=.{1,64}$)[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$"
);
grammar_type!(
    /// A primitive at an immutable version: `text@1`.
    PrimitiveRef, "primitive reference", text::is_primitive_ref,
    "^[a-z][a-z0-9_]{0,63}@[1-9][0-9]{0,8}$"
);
grammar_type!(
    /// A fractional index; siblings sort by its bytes.
    Order, "order key", text::is_order, "^[0-9a-z]{0,63}[1-9a-z]$"
);
grammar_type!(
    /// A BLAKE3 content hash in lowercase hex.
    ContentHash, "hash", text::is_hash, "^[0-9a-f]{64}$"
);
grammar_type!(
    /// An sRGB color: `#rrggbb`, lowercase.
    Srgb, "sRGB color", text::is_srgb, "^#[0-9a-f]{6}$"
);
grammar_type!(
    /// The language text is set in: BCP 47 language, optional script and region (`tr`,
    /// `en-US`). Shaping reads it (`locl`); so will casing and line breaking.
    Language, "language tag", text::is_language,
    "^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$"
);
grammar_type!(
    /// Where a token came from (`atelier.motion@1`, `document`); also an actor id.
    Source, "source", text::is_source, "^[a-z0-9_.:@/-]{1,128}$"
);
grammar_type!(
    /// A UUID, lowercase 8-4-4-4-12.
    Uuid, "UUID", text::is_uuid,
    "^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$"
);
grammar_type!(
    /// An instant the solver computes: `title.enter.end`, `film.start` (`spec/03` §1).
    Anchor, "anchor", is_anchor,
    r"^[a-z][a-z0-9_]{0,63}(\.(?!(start|end)\.)[a-z][a-z0-9_]{0,63})?\.(start|end)$"
);
grammar_type!(
    /// A position or a canvas line on one axis: `title.x`, `film.safe_left` (`spec/03` §10.1).
    SpaceAnchor, "spatial anchor", is_space_anchor,
    r"^[a-z][a-z0-9_]{0,63}\.(x|y|left|center_x|right|safe_left|safe_right|top|center_y|bottom|safe_top|safe_bottom)$"
);
grammar_type!(
    /// A place in the state: 1–6 `/`-separated `TokenId` parts (`spec/04` §3).
    Path, "path", text::is_path,
    r"^(?=[a-z0-9_.]{1,64}(/|$))[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*(/(?=[a-z0-9_.]{1,64}(/|$))[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*){0,5}$"
);

fn is_anchor(s: &str) -> bool {
    text::anchor_parts(s).is_some()
}

impl Anchor {
    /// The anchor's parts; always `Some`, since the grammar was checked on construction.
    #[must_use]
    pub fn parts(&self) -> Option<text::AnchorParts<'_>> {
        text::anchor_parts(&self.0)
    }
}

impl ContentHash {
    /// The plain BLAKE3 of `bytes`, as an asset's content hash (`spec/05` §2).
    #[must_use]
    pub fn of(bytes: &[u8]) -> ContentHash {
        ContentHash(blake3::hash(bytes).to_hex().to_string())
    }
}

fn is_space_anchor(s: &str) -> bool {
    text::space_anchor_parts(s).is_some()
}

impl SpaceAnchor {
    /// The anchor's parts; always `Some`, since the grammar was checked on construction.
    #[must_use]
    pub fn parts(&self) -> Option<text::SpaceAnchorParts<'_>> {
        text::space_anchor_parts(&self.0)
    }
}

impl Path {
    /// The `/`-separated parts.
    pub fn segments(&self) -> impl Iterator<Item = &str> {
        self.0.split('/')
    }

    /// Whether one path is a part-wise prefix of the other (`spec/04` §5).
    #[must_use]
    pub fn touches(&self, other: &Path) -> bool {
        self.segments().zip(other.segments()).all(|(a, b)| a == b)
    }
}

macro_rules! text_type {
    ($(#[$doc:meta])* $name:ident, newline: $newline:literal, $pattern:literal) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
        #[serde(transparent)]
        pub struct $name(#[schemars(length(min = 1, max = 500), pattern($pattern))] String);

        impl $name {
            /// Checks the text rules.
            ///
            /// # Errors
            ///
            /// `forbidden_char`, `not_nfc` or `range` (length).
            pub fn new(s: impl Into<String>) -> Result<$name, Issue> {
                let s = s.into();
                text::check_text(&s).map_err(|(code, detail)| Issue::new(code, "", detail))?;
                Self::check(&s).map_err(|(code, detail)| Issue::new(code, "", detail))?;
                Ok($name(s))
            }

            fn check(s: &str) -> Result<(), (Code, String)> {
                if !$newline && s.contains('\n') {
                    return Err((Code::ForbiddenChar, "a line break is allowed only in user-visible text".into()));
                }
                let n = text::scalar_count(s);
                if !(1..=500).contains(&n) {
                    return Err((Code::Range, format!("{n} characters; 1–500 allowed")));
                }
                Ok(())
            }

            /// The text.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<$name, D::Error> {
                let s = String::deserialize(deserializer)?;
                Self::check(&s).map_err(|(code, detail)| coded(code, detail))?;
                Ok($name(s))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

text_type!(
    /// User-visible text (`{"text": …}`): 1–500 scalar values, line breaks allowed.
    Text, newline: true, "^[^\\u0000-\\u0009\\u000b-\\u001f]*$"
);
text_type!(
    /// A reason or description (`cause`, `intent`, `note`…): 1–500 scalar values, one line.
    Description, newline: false, "^[^\\u0000-\\u001f]*$"
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn construction_checks() {
        assert!(Id::new("title").is_ok());
        assert_eq!(Id::new("Title").unwrap_err().code, Code::SyntaxId);
        assert!(Anchor::new("title.enter.end").is_ok());
        assert!(Anchor::new("title.end.end").is_err());
        assert_eq!(
            Description::new("a\nb").unwrap_err().code,
            Code::ForbiddenChar
        );
        assert!(Text::new("a\nb").is_ok());
        assert_eq!(Text::new("").unwrap_err().code, Code::Range);
        assert_eq!(Text::new("ş".repeat(501)).unwrap_err().code, Code::Range);
        assert!(Text::new("ş".repeat(500)).is_ok());
    }

    #[test]
    fn touches_is_prefix_either_way() {
        let lock = Path::new("nodes/title/props/text").unwrap();
        assert!(lock.touches(&Path::new("nodes/title").unwrap()));
        assert!(Path::new("nodes/title").unwrap().touches(&lock));
        assert!(!lock.touches(&Path::new("nodes/title/props/style").unwrap()));
        assert!(!lock.touches(&Path::new("nodes/titles").unwrap()));
    }
}
