//! The value model, the strict parser and the canonical writer (`spec/01` §1, §2, §7, §8).
//!
//! Numbers go from text straight to `i64`; nothing passes through a float. Objects are
//! `BTreeMap`s, so iteration is byte order and the canonical writer is a plain walk.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::error::{Code, Issue};
use crate::text;

/// The largest magnitude an integer may have: 2⁵³ − 1 (`spec/01` §2).
pub const MAX_SAFE_INT: i64 = (1 << 53) - 1;

/// The deepest nesting of objects and arrays; the root object is depth 1 (`spec/01` §8).
pub const MAX_DEPTH: usize = 64;

/// A value of the document model: no null, no float (`spec/01` §1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `true` or `false`.
    Bool(bool),
    /// An integer in ±(2⁵³ − 1).
    Int(i64),
    /// NFC text without forbidden code points.
    String(String),
    /// An ordered list.
    Array(Vec<Value>),
    /// Members in key byte order.
    Object(BTreeMap<String, Value>),
}

impl Value {
    /// The member `key`, if this is an object that has it.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Object(map) => map.get(key),
            _ => None,
        }
    }

    /// The text, if this is a string.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    /// The integer, if this is one.
    #[must_use]
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    /// The members, if this is an object.
    #[must_use]
    pub fn as_object(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The members, if this is an object.
    pub fn as_object_mut(&mut self) -> Option<&mut BTreeMap<String, Value>> {
        match self {
            Value::Object(map) => Some(map),
            _ => None,
        }
    }

    /// The JSON type name, for messages.
    #[must_use]
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Bool(_) => "boolean",
            Value::Int(_) => "integer",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }
}

/// Parses JSON text under the rules of `spec/01` §8. The first violation stops the parse.
///
/// # Errors
///
/// One issue with the spec's code (`syntax`, `duplicate_key`, `null`, `not_integer`,
/// `int_range`, `not_nfc`, `forbidden_char`) and the path where it was found.
pub fn parse(input: &[u8]) -> Result<Value, Issue> {
    let Ok(text) = std::str::from_utf8(input) else {
        return Err(Issue::new(Code::Syntax, "", "input is not valid UTF-8"));
    };
    let mut parser = Parser {
        text,
        s: text.as_bytes(),
        pos: 0,
        path: Vec::new(),
    };
    parser.skip_ws();
    let value = parser.value(1)?;
    parser.skip_ws();
    if parser.pos != parser.s.len() {
        return Err(parser.err(Code::Syntax, "trailing characters after the value"));
    }
    Ok(value)
}

struct Parser<'a> {
    text: &'a str,
    s: &'a [u8],
    pos: usize,
    path: Vec<String>,
}

impl Parser<'_> {
    fn err(&self, code: Code, detail: impl Into<String>) -> Issue {
        Issue::new(code, self.path.join("/"), detail)
    }

    fn syntax(&self, what: &str) -> Issue {
        self.err(Code::Syntax, format!("{what} at byte {}", self.pos))
    }

    fn peek(&self) -> Option<u8> {
        self.s.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while let Some(b' ' | b'\t' | b'\n' | b'\r') = self.peek() {
            self.pos += 1;
        }
    }

    fn literal(&mut self, word: &[u8]) -> bool {
        if self.s[self.pos..].starts_with(word) {
            self.pos += word.len();
            true
        } else {
            false
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Issue> {
        match self.peek() {
            Some(b'{') => self.object(depth),
            Some(b'[') => self.array(depth),
            Some(b'"') => self.string().map(Value::String),
            Some(b'-' | b'0'..=b'9') => self.number().map(Value::Int),
            Some(b't') if self.literal(b"true") => Ok(Value::Bool(true)),
            Some(b'f') if self.literal(b"false") => Ok(Value::Bool(false)),
            Some(b'n') if self.literal(b"null") => Err(self.err(Code::Null, "null is not a value")),
            Some(_) => Err(self.syntax("unexpected character")),
            None => Err(self.syntax("unexpected end of input")),
        }
    }

    fn enter(&self, depth: usize) -> Result<(), Issue> {
        if depth > MAX_DEPTH {
            Err(self.err(Code::Syntax, format!("nesting deeper than {MAX_DEPTH}")))
        } else {
            Ok(())
        }
    }

    fn object(&mut self, depth: usize) -> Result<Value, Issue> {
        self.enter(depth)?;
        self.pos += 1;
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Value::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(self.syntax("expected a key"));
            }
            let key = self.string()?;
            self.skip_ws();
            if self.peek() != Some(b':') {
                return Err(self.syntax("expected ':'"));
            }
            self.pos += 1;
            self.skip_ws();
            self.path.push(key);
            let value = self.value(depth + 1)?;
            let Some(key) = self.path.pop() else {
                return Err(self.syntax("parser path underflow"));
            };
            if map.contains_key(&key) {
                self.path.push(key);
                let issue = self.err(Code::DuplicateKey, "key appears twice in one object");
                return Err(issue);
            }
            map.insert(key, value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Value::Object(map));
                }
                _ => return Err(self.syntax("expected ',' or '}'")),
            }
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, Issue> {
        self.enter(depth)?;
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Value::Array(items));
        }
        loop {
            self.skip_ws();
            self.path.push(items.len().to_string());
            let value = self.value(depth + 1)?;
            self.path.pop();
            items.push(value);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Value::Array(items));
                }
                _ => return Err(self.syntax("expected ',' or ']'")),
            }
        }
    }

    /// RFC 8259 number grammar first; then the document's integer rules.
    fn number(&mut self) -> Result<i64, Issue> {
        let start = self.pos;
        let negative = self.peek() == Some(b'-');
        if negative {
            self.pos += 1;
        }
        let int_start = self.pos;
        match self.peek() {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                while let Some(b'0'..=b'9') = self.peek() {
                    self.pos += 1;
                }
            }
            _ => return Err(self.syntax("invalid number")),
        }
        let int_end = self.pos;
        let mut fractional = false;
        if self.peek() == Some(b'.') {
            self.pos += 1;
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.syntax("invalid number"));
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
            fractional = true;
        }
        if let Some(b'e' | b'E') = self.peek() {
            self.pos += 1;
            if let Some(b'+' | b'-') = self.peek() {
                self.pos += 1;
            }
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(self.syntax("invalid number"));
            }
            while let Some(b'0'..=b'9') = self.peek() {
                self.pos += 1;
            }
            fractional = true;
        }
        let token = self.text.get(start..self.pos).unwrap_or_default();
        if fractional {
            return Err(self.err(Code::NotInteger, format!("{token} is not an integer")));
        }
        let digits = &self.s[int_start..int_end];
        if negative && digits == b"0" {
            return Err(self.err(Code::NotInteger, "-0 is not allowed"));
        }
        let mut magnitude: i64 = 0;
        for &d in digits {
            magnitude = magnitude * 10 + i64::from(d - b'0');
            if magnitude > MAX_SAFE_INT {
                return Err(self.err(Code::IntRange, format!("{token} is outside ±(2^53 − 1)")));
            }
        }
        Ok(if negative { -magnitude } else { magnitude })
    }

    fn string(&mut self) -> Result<String, Issue> {
        self.pos += 1;
        let mut out = String::new();
        loop {
            let run = self.pos;
            while let Some(b) = self.peek() {
                if b == b'"' || b == b'\\' || b < 0x20 {
                    break;
                }
                self.pos += 1;
            }
            // The run starts and stops at ASCII bytes, so both ends are char boundaries.
            let Some(chunk) = self.text.get(run..self.pos) else {
                return Err(self.syntax("invalid string"));
            };
            out.push_str(chunk);
            match self.peek() {
                Some(b'"') => {
                    self.pos += 1;
                    break;
                }
                Some(b'\\') => {
                    self.pos += 1;
                    let c = self.escape()?;
                    out.push(c);
                }
                Some(_) => return Err(self.syntax("unescaped control character in a string")),
                None => return Err(self.syntax("unterminated string")),
            }
        }
        text::check_text(&out).map_err(|(code, detail)| self.err(code, detail))?;
        Ok(out)
    }

    fn escape(&mut self) -> Result<char, Issue> {
        let Some(b) = self.peek() else {
            return Err(self.syntax("unterminated escape"));
        };
        self.pos += 1;
        Ok(match b {
            b'"' => '"',
            b'\\' => '\\',
            b'/' => '/',
            b'b' => '\u{8}',
            b'f' => '\u{c}',
            b'n' => '\n',
            b'r' => '\r',
            b't' => '\t',
            b'u' => {
                let hi = self.hex4()?;
                if (0xd800..0xdc00).contains(&hi) {
                    if !self.literal(b"\\u") {
                        return Err(self.syntax("unpaired surrogate escape"));
                    }
                    let lo = self.hex4()?;
                    if !(0xdc00..0xe000).contains(&lo) {
                        return Err(self.syntax("unpaired surrogate escape"));
                    }
                    let scalar = 0x10000 + ((hi - 0xd800) << 10) + (lo - 0xdc00);
                    char::from_u32(scalar).ok_or_else(|| self.syntax("invalid escape"))?
                } else {
                    char::from_u32(hi).ok_or_else(|| self.syntax("unpaired surrogate escape"))?
                }
            }
            _ => return Err(self.syntax("invalid escape")),
        })
    }

    fn hex4(&mut self) -> Result<u32, Issue> {
        let mut n = 0;
        for _ in 0..4 {
            let digit = match self.peek() {
                Some(b @ b'0'..=b'9') => b - b'0',
                Some(b @ b'a'..=b'f') => b - b'a' + 10,
                Some(b @ b'A'..=b'F') => b - b'A' + 10,
                _ => return Err(self.syntax("invalid \\u escape")),
            };
            n = n * 16 + u32::from(digit);
            self.pos += 1;
        }
        Ok(n)
    }
}

/// The canonical byte sequence of a value (`spec/01` §7).
#[must_use]
pub fn encode(value: &Value) -> Vec<u8> {
    let mut out = String::new();
    write_value(&mut out, value, None, 0);
    out.into_bytes()
}

/// Indented JSON with members in byte order, for generated files people read.
#[must_use]
pub fn encode_pretty(value: &Value) -> String {
    let mut out = String::new();
    write_value(&mut out, value, Some(2), 0);
    out.push('\n');
    out
}

fn newline(out: &mut String, indent: Option<usize>, level: usize) {
    if let Some(width) = indent {
        out.push('\n');
        out.extend(std::iter::repeat_n(' ', width * level));
    }
}

fn write_value(out: &mut String, value: &Value, indent: Option<usize>, level: usize) {
    match value {
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => {
            let _ = write!(out, "{n}");
        }
        Value::String(s) => write_string(out, s),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, indent, level + 1);
                write_value(out, item, indent, level + 1);
            }
            if !items.is_empty() {
                newline(out, indent, level);
            }
            out.push(']');
        }
        Value::Object(map) => {
            out.push('{');
            for (i, (key, item)) in map.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                newline(out, indent, level + 1);
                write_string(out, key);
                out.push(':');
                if indent.is_some() {
                    out.push(' ');
                }
                write_value(out, item, indent, level + 1);
            }
            if !map.is_empty() {
                newline(out, indent, level);
            }
            out.push('}');
        }
    }
}

/// Escapes only `"`, `\` and U+000A. Other control characters cannot occur in a valid
/// value; if a value built in code carries one, `\u` keeps the output parseable, and the
/// parser then rejects it with `forbidden_char`.
fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(input: &str) -> Code {
        parse(input.as_bytes()).unwrap_err().code
    }

    #[test]
    fn spec_example_is_179_bytes() {
        let input = r#"{
          "tokens": {
            "spring.smooth": { "source": "atelier.motion@1", "kind": "spring", "bounce_milli": 0, "duration_ms": 500 }
          },
          "text": { "text": "Zamanı \"kurallar\"\nbelirler" },
          "offset": { "ms": -120 }
        }"#;
        let bytes = encode(&parse(input.as_bytes()).unwrap());
        let expected = r#"{"offset":{"ms":-120},"text":{"text":"Zamanı \"kurallar\"\nbelirler"},"tokens":{"spring.smooth":{"bounce_milli":0,"duration_ms":500,"kind":"spring","source":"atelier.motion@1"}}}"#;
        assert_eq!(String::from_utf8(bytes.clone()).unwrap(), expected);
        assert_eq!(bytes.len(), 179);
    }

    #[test]
    fn numbers() {
        assert_eq!(parse(b"0").unwrap(), Value::Int(0));
        assert_eq!(parse(b"-120").unwrap(), Value::Int(-120));
        assert_eq!(
            parse(b"9007199254740991").unwrap(),
            Value::Int(MAX_SAFE_INT)
        );
        assert_eq!(
            parse(b"-9007199254740991").unwrap(),
            Value::Int(-MAX_SAFE_INT)
        );
        assert_eq!(code("9007199254740992"), Code::IntRange);
        assert_eq!(code("123456789012345678901234567890"), Code::IntRange);
        assert_eq!(code("-0"), Code::NotInteger);
        assert_eq!(code("0.5"), Code::NotInteger);
        assert_eq!(code("1.0"), Code::NotInteger);
        assert_eq!(code("1e3"), Code::NotInteger);
        assert_eq!(code("01"), Code::Syntax);
        assert_eq!(code("+1"), Code::Syntax);
        assert_eq!(code("1."), Code::Syntax);
        assert_eq!(code("-"), Code::Syntax);
    }

    #[test]
    fn rejections() {
        assert_eq!(code("null"), Code::Null);
        assert_eq!(code(r#"{"a":null}"#), Code::Null);
        assert_eq!(code(r#"{"a":1,"a":2}"#), Code::DuplicateKey);
        assert_eq!(code(r#"{"a":1,"\u0061":2}"#), Code::DuplicateKey);
        assert_eq!(code(r#""\ud800""#), Code::Syntax);
        assert_eq!(code(r#""\udc00""#), Code::Syntax);
        assert_eq!(code("\"a\u{1}b\""), Code::Syntax);
        assert_eq!(code(r#""\u0001""#), Code::ForbiddenChar);
        assert_eq!(code(r#""\u007f""#), Code::ForbiddenChar);
        assert_eq!(code("\"\u{2028}\""), Code::ForbiddenChar);
        assert_eq!(code("\"\u{378}\""), Code::ForbiddenChar);
        assert_eq!(code("\"e\u{301}\""), Code::NotNfc);
        assert_eq!(code("\u{feff}{}"), Code::Syntax);
        assert_eq!(code("{} {}"), Code::Syntax);
        assert_eq!(code(""), Code::Syntax);
        assert_eq!(parse(&[0x22, 0xff, 0x22]).unwrap_err().code, Code::Syntax);
        assert_eq!(parse(br#""\n""#).unwrap(), Value::String("\n".into()));
        // Assigned and NFC: valid text here; emoji are a linter matter (TYP-18).
        assert_eq!(
            parse(br#""\ud83d\ude00""#).unwrap(),
            Value::String("\u{1f600}".into())
        );
    }

    #[test]
    fn depth_limit() {
        let ok = format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
        assert!(parse(ok.as_bytes()).is_ok());
        let deep = format!("{}{}", "[".repeat(MAX_DEPTH + 1), "]".repeat(MAX_DEPTH + 1));
        assert_eq!(code(&deep), Code::Syntax);
        let very_deep = "[".repeat(100_000);
        assert_eq!(code(&very_deep), Code::Syntax);
    }

    #[test]
    fn error_paths() {
        let issue = parse(br#"{"nodes":{"a":{"x":[1,2.5]}}}"#).unwrap_err();
        assert_eq!(issue.path, "nodes/a/x/1");
        assert_eq!(issue.code, Code::NotInteger);
    }

    #[test]
    fn pretty_reparses_to_the_same_value() {
        let v = parse(br#"{"b":[1,{"c":"d"}],"a":{},"e":[]}"#).unwrap();
        assert_eq!(parse(encode_pretty(&v).as_bytes()).unwrap(), v);
    }
}
