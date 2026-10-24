//! Typing a parsed [`Value`] with serde, keeping the spec's rejection codes.
//!
//! The parser has already enforced the value rules. This layer maps serde's structured errors
//! (`missing_field`, `unknown_field`, `invalid_type`, `unknown_variant`) to codes and records
//! the path. Objects only become records and arrays only become lists: serde's habit of
//! reading a struct from a sequence is refused, and tagged unions are read through
//! [`tagged`] instead of serde's buffering, which would allow it.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{
    self, DeserializeOwned, DeserializeSeed, EnumAccess, Error as _, MapAccess, SeqAccess,
    Unexpected, VariantAccess, Visitor,
};
use serde::{Deserialize, Deserializer, forward_to_deserialize_any};

use crate::error::{Code, Issue};
use crate::json::{MAX_SAFE_INT, Value};

/// A typing error: a code, the path from the value being typed, and a detail.
#[derive(Debug)]
pub(crate) struct DeError {
    pub(crate) code: Code,
    pub(crate) path: Vec<String>,
    pub(crate) detail: String,
}

/// Marks a custom message that carries a code and a path through serde (see [`coded`]).
const MARK: char = '\u{1}';

impl DeError {
    pub(crate) fn new(code: Code, detail: impl Into<String>) -> DeError {
        DeError {
            code,
            path: Vec::new(),
            detail: detail.into(),
        }
    }

    pub(crate) fn at(mut self, segment: &str) -> DeError {
        self.path.insert(0, segment.to_owned());
        self
    }

    pub(crate) fn into_issue(self) -> Issue {
        Issue::new(self.code, self.path.join("/"), self.detail)
    }

    /// Carries this error through another deserializer's error type, losslessly when that
    /// type is `DeError` again.
    pub(crate) fn reraise<E: de::Error>(self) -> E {
        E::custom(format_args!(
            "{MARK}{}{MARK}{}{MARK}{}",
            self.code,
            self.path.join("/"),
            self.detail
        ))
    }
}

/// An error with a spec code from inside a `Deserialize` impl.
pub(crate) fn coded<E: de::Error>(code: Code, detail: impl fmt::Display) -> E {
    DeError::new(code, detail.to_string()).reraise()
}

impl fmt::Display for DeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} at {}: {}",
            self.code,
            self.path.join("/"),
            self.detail
        )
    }
}

impl std::error::Error for DeError {}

impl de::Error for DeError {
    fn custom<T: fmt::Display>(msg: T) -> DeError {
        let msg = msg.to_string();
        let mut parts = msg.splitn(4, MARK);
        if let (Some(""), Some(code), Some(path), Some(detail)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
            && let Some(code) = Code::from_name(code)
        {
            let path = if path.is_empty() {
                Vec::new()
            } else {
                path.split('/').map(str::to_owned).collect()
            };
            return DeError {
                code,
                path,
                detail: detail.to_owned(),
            };
        }
        DeError::new(Code::WrongType, msg)
    }

    fn invalid_type(unexp: Unexpected<'_>, exp: &dyn de::Expected) -> DeError {
        DeError::new(Code::WrongType, format!("expected {exp}, found {unexp}"))
    }

    fn invalid_value(unexp: Unexpected<'_>, exp: &dyn de::Expected) -> DeError {
        DeError::new(Code::WrongType, format!("expected {exp}, found {unexp}"))
    }

    fn invalid_length(len: usize, exp: &dyn de::Expected) -> DeError {
        DeError::new(
            Code::WrongType,
            format!("expected {exp}, found {len} elements"),
        )
    }

    fn unknown_variant(variant: &str, expected: &'static [&'static str]) -> DeError {
        DeError::new(
            Code::WrongType,
            format!("`{variant}` is not one of {}", expected.join(", ")),
        )
    }

    fn unknown_field(field: &str, _expected: &'static [&'static str]) -> DeError {
        DeError::new(Code::UnknownField, format!("`{field}` is not a field here")).at(field)
    }

    fn missing_field(field: &'static str) -> DeError {
        DeError::new(Code::MissingField, format!("`{field}` is required"))
    }

    fn duplicate_field(field: &'static str) -> DeError {
        DeError::new(Code::DuplicateKey, format!("`{field}` appears twice")).at(field)
    }
}

/// Types `value` as `T`.
pub(crate) fn from_value<T: DeserializeOwned>(value: &Value) -> Result<T, DeError> {
    T::deserialize(ValueDe(value))
}

/// Reads a `kind`-, `mode`- or `type`-tagged union. `content` is `None` when the variant's
/// fields sit beside the tag and `Some(key)` when they sit under `key` (adjacent tagging).
pub(crate) fn tagged<'de, D, T>(
    deserializer: D,
    tag: &'static str,
    content: Option<&'static str>,
    variants: &'static [&'static str],
    pick: impl FnOnce(&str, &Value) -> Result<T, DeError>,
) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Value::deserialize(deserializer)?;
    let read = || {
        let Value::Object(mut map) = value else {
            return Err(DeError::new(
                Code::WrongType,
                format!("expected an object, found {}", value.type_name()),
            ));
        };
        let Some(name) = map.remove(tag) else {
            return Err(DeError::missing_field(tag));
        };
        let Value::String(name) = name else {
            let found = name.type_name();
            return Err(
                DeError::new(Code::WrongType, format!("expected a string, found {found}")).at(tag),
            );
        };
        if !variants.contains(&name.as_str()) {
            return Err(DeError::unknown_variant(&name, variants).at(tag));
        }
        match content {
            None => pick(&name, &Value::Object(map)),
            Some(key) => {
                let inner = map.remove(key).ok_or_else(|| DeError::missing_field(key))?;
                if let Some(extra) = map.keys().next() {
                    return Err(DeError::unknown_field(extra, &[]));
                }
                pick(&name, &inner).map_err(|e| e.at(key))
            }
        }
    };
    read().map_err(DeError::reraise)
}

/// For a unit variant of a tagged union: nothing may sit beside the tag.
pub(crate) fn no_fields(rest: &Value) -> Result<(), DeError> {
    match rest.as_object().and_then(|m| m.keys().next()) {
        Some(extra) => Err(DeError::unknown_field(extra, &[])),
        None => Ok(()),
    }
}

/// Deserializes from a borrowed [`Value`].
pub(crate) struct ValueDe<'a>(pub(crate) &'a Value);

fn unexpected(value: &Value) -> Unexpected<'_> {
    match value {
        Value::Bool(b) => Unexpected::Bool(*b),
        Value::Int(n) => Unexpected::Signed(*n),
        Value::String(s) => Unexpected::Str(s),
        Value::Array(_) => Unexpected::Seq,
        Value::Object(_) => Unexpected::Map,
    }
}

impl<'de> Deserializer<'de> for ValueDe<'de> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::Bool(b) => visitor.visit_bool(*b),
            Value::Int(n) => visitor.visit_i64(*n),
            Value::String(s) => visitor.visit_borrowed_str(s),
            Value::Array(items) => visitor.visit_seq(SeqDe {
                items: items.iter().enumerate(),
            }),
            Value::Object(map) => visitor.visit_map(MapDe {
                entries: map.iter(),
                value: None,
            }),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::Bool(b) => visitor.visit_bool(*b),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::Int(n) => visitor.visit_i64(*n),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::String(s) => visitor.visit_borrowed_str(s),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    /// Absence is the only way to say "none"; a present value is always `Some`.
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        visitor.visit_some(self)
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        Err(DeError::invalid_type(unexpected(self.0), &visitor))
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::Array(items) => visitor.visit_seq(SeqDe {
                items: items.iter().enumerate(),
            }),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, DeError> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        match self.0 {
            Value::Object(map) => visitor.visit_map(MapDe {
                entries: map.iter(),
                value: None,
            }),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DeError> {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DeError> {
        match self.0 {
            Value::String(s) => visitor.visit_enum(EnumDe {
                name: s,
                value: None,
            }),
            Value::Object(map) if map.len() == 1 => {
                let Some((name, value)) = map.iter().next() else {
                    return Err(DeError::new(
                        Code::WrongType,
                        "expected an object with one key",
                    ));
                };
                visitor.visit_enum(EnumDe {
                    name,
                    value: Some(value),
                })
            }
            Value::Object(map) => Err(DeError::new(
                Code::WrongType,
                format!(
                    "expected an object with exactly one key, found {}",
                    map.len()
                ),
            )),
            other => Err(DeError::invalid_type(unexpected(other), &visitor)),
        }
    }

    fn deserialize_identifier<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_str(visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        self.deserialize_any(visitor)
    }
}

struct SeqDe<'a> {
    items: std::iter::Enumerate<std::slice::Iter<'a, Value>>,
}

impl<'de> SeqAccess<'de> for SeqDe<'de> {
    type Error = DeError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, DeError> {
        match self.items.next() {
            Some((i, item)) => seed
                .deserialize(ValueDe(item))
                .map(Some)
                .map_err(|e| e.at(&i.to_string())),
            None => Ok(None),
        }
    }
}

struct MapDe<'a> {
    entries: std::collections::btree_map::Iter<'a, String, Value>,
    value: Option<(&'a str, &'a Value)>,
}

impl<'de> MapAccess<'de> for MapDe<'de> {
    type Error = DeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, DeError> {
        match self.entries.next() {
            Some((key, value)) => {
                self.value = Some((key, value));
                seed.deserialize(KeyDe(key)).map(Some).map_err(|e| {
                    // A bad key is reported at the key, whether or not the error knows it.
                    if e.path.first().map(String::as_str) == Some(key.as_str()) {
                        e
                    } else {
                        e.at(key)
                    }
                })
            }
            None => Ok(None),
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, DeError> {
        let Some((key, value)) = self.value.take() else {
            return Err(DeError::new(
                Code::Syntax,
                "map value requested before its key",
            ));
        };
        seed.deserialize(ValueDe(value)).map_err(|e| e.at(key))
    }
}

/// An object key: always a string.
struct KeyDe<'a>(&'a str);

impl<'de> Deserializer<'de> for KeyDe<'de> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DeError> {
        visitor.visit_borrowed_str(self.0)
    }

    forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes byte_buf option
        unit unit_struct newtype_struct seq tuple tuple_struct map struct enum identifier ignored_any
    }
}

struct EnumDe<'a> {
    name: &'a str,
    value: Option<&'a Value>,
}

impl<'de> EnumAccess<'de> for EnumDe<'de> {
    type Error = DeError;
    type Variant = VariantDe<'de>;

    fn variant_seed<V: DeserializeSeed<'de>>(
        self,
        seed: V,
    ) -> Result<(V::Value, VariantDe<'de>), DeError> {
        let variant = seed.deserialize(KeyDe(self.name))?;
        Ok((
            variant,
            VariantDe {
                name: self.name,
                value: self.value,
            },
        ))
    }
}

struct VariantDe<'a> {
    name: &'a str,
    value: Option<&'a Value>,
}

impl VariantDe<'_> {
    fn needs_value(&self) -> DeError {
        DeError::new(
            Code::WrongType,
            format!("`{}` must be an object with one key", self.name),
        )
    }
}

impl<'de> VariantAccess<'de> for VariantDe<'de> {
    type Error = DeError;

    fn unit_variant(self) -> Result<(), DeError> {
        match self.value {
            None => Ok(()),
            Some(_) => Err(DeError::new(
                Code::WrongType,
                format!("`{}` is a plain string", self.name),
            )),
        }
    }

    fn newtype_variant_seed<T: DeserializeSeed<'de>>(self, seed: T) -> Result<T::Value, DeError> {
        match self.value {
            Some(value) => seed
                .deserialize(ValueDe(value))
                .map_err(|e| e.at(self.name)),
            None => Err(self.needs_value()),
        }
    }

    fn tuple_variant<V: Visitor<'de>>(self, _len: usize, visitor: V) -> Result<V::Value, DeError> {
        match self.value {
            Some(value) => ValueDe(value)
                .deserialize_seq(visitor)
                .map_err(|e| e.at(self.name)),
            None => Err(self.needs_value()),
        }
    }

    fn struct_variant<V: Visitor<'de>>(
        self,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, DeError> {
        match self.value {
            Some(value) => ValueDe(value)
                .deserialize_map(visitor)
                .map_err(|e| e.at(self.name)),
            None => Err(self.needs_value()),
        }
    }
}

/// Reading a [`Value`] back out of a deserializer, for the tagged unions above.
impl<'de> Deserialize<'de> for Value {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(ValueVisitor)
    }
}

struct ValueVisitor;

impl<'de> Visitor<'de> for ValueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a JSON value without null or fractions")
    }

    fn visit_bool<E: de::Error>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }

    fn visit_i64<E: de::Error>(self, n: i64) -> Result<Value, E> {
        if n.unsigned_abs() > MAX_SAFE_INT.unsigned_abs() {
            return Err(coded(Code::IntRange, format!("{n} is outside ±(2^53 − 1)")));
        }
        Ok(Value::Int(n))
    }

    fn visit_u64<E: de::Error>(self, n: u64) -> Result<Value, E> {
        match i64::try_from(n) {
            Ok(n) => self.visit_i64(n),
            Err(_) => Err(coded(Code::IntRange, format!("{n} is outside ±(2^53 − 1)"))),
        }
    }

    fn visit_f64<E: de::Error>(self, n: f64) -> Result<Value, E> {
        Err(coded(Code::NotInteger, format!("{n} is not an integer")))
    }

    fn visit_str<E: de::Error>(self, s: &str) -> Result<Value, E> {
        Ok(Value::String(s.to_owned()))
    }

    fn visit_string<E: de::Error>(self, s: String) -> Result<Value, E> {
        Ok(Value::String(s))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Err(coded(Code::Null, "null is not a value"))
    }

    fn visit_none<E: de::Error>(self) -> Result<Value, E> {
        Err(coded(Code::Null, "null is not a value"))
    }

    fn visit_some<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut out = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            if out.contains_key(&key) {
                return Err(coded(Code::DuplicateKey, format!("`{key}` appears twice")));
            }
            let value = map.next_value()?;
            out.insert(key, value);
        }
        Ok(Value::Object(out))
    }
}
