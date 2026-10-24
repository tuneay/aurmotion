//! Turning the typed model into a [`Value`] through serde, so serialization reads the same
//! serde attributes the JSON Schema is generated from (ADR 0016).

use std::collections::BTreeMap;
use std::fmt;

use serde::ser::{self, Impossible, Serialize};

use crate::json::{MAX_SAFE_INT, Value};

/// A value the document model cannot hold: a float, a null, an unsafe integer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SerError(String);

impl fmt::Display for SerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SerError {}

impl ser::Error for SerError {
    fn custom<T: fmt::Display>(msg: T) -> SerError {
        SerError(msg.to_string())
    }
}

/// Serializes `value` into the document's value model.
///
/// # Errors
///
/// If `value` contains a float, a null or an integer outside ±(2⁵³ − 1). The model's own
/// types never do.
pub fn to_value<T: Serialize + ?Sized>(value: &T) -> Result<Value, SerError> {
    value.serialize(ValueSer)
}

impl Serialize for Value {
    fn serialize<S: ser::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use ser::{SerializeMap, SerializeSeq};
        match self {
            Value::Bool(b) => serializer.serialize_bool(*b),
            Value::Int(n) => serializer.serialize_i64(*n),
            Value::String(s) => serializer.serialize_str(s),
            Value::Array(items) => {
                let mut seq = serializer.serialize_seq(Some(items.len()))?;
                for item in items {
                    seq.serialize_element(item)?;
                }
                seq.end()
            }
            Value::Object(map) => {
                let mut out = serializer.serialize_map(Some(map.len()))?;
                for (k, v) in map {
                    out.serialize_entry(k, v)?;
                }
                out.end()
            }
        }
    }
}

struct ValueSer;

fn int(n: i128) -> Result<Value, SerError> {
    if n.unsigned_abs() > MAX_SAFE_INT.unsigned_abs().into() {
        return Err(SerError(format!("{n} is outside ±(2^53 − 1)")));
    }
    i64::try_from(n)
        .map(Value::Int)
        .map_err(|_| SerError(format!("{n} does not fit")))
}

fn unsupported(what: &str) -> SerError {
    SerError(format!("{what} has no place in the document model"))
}

impl ser::Serializer for ValueSer {
    type Ok = Value;
    type Error = SerError;
    type SerializeSeq = SeqSer;
    type SerializeTuple = SeqSer;
    type SerializeTupleStruct = SeqSer;
    type SerializeTupleVariant = Impossible<Value, SerError>;
    type SerializeMap = MapSer;
    type SerializeStruct = MapSer;
    type SerializeStructVariant = VariantSer;

    fn serialize_bool(self, v: bool) -> Result<Value, SerError> {
        Ok(Value::Bool(v))
    }

    fn serialize_i8(self, v: i8) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_i16(self, v: i16) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_i32(self, v: i32) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_i64(self, v: i64) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_i128(self, v: i128) -> Result<Value, SerError> {
        int(v)
    }

    fn serialize_u8(self, v: u8) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_u16(self, v: u16) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_u32(self, v: u32) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_u64(self, v: u64) -> Result<Value, SerError> {
        int(v.into())
    }

    fn serialize_f32(self, _v: f32) -> Result<Value, SerError> {
        Err(unsupported("a float"))
    }

    fn serialize_f64(self, _v: f64) -> Result<Value, SerError> {
        Err(unsupported("a float"))
    }

    fn serialize_char(self, v: char) -> Result<Value, SerError> {
        Ok(Value::String(v.to_string()))
    }

    fn serialize_str(self, v: &str) -> Result<Value, SerError> {
        Ok(Value::String(v.to_owned()))
    }

    fn serialize_bytes(self, _v: &[u8]) -> Result<Value, SerError> {
        Err(unsupported("raw bytes"))
    }

    fn serialize_none(self) -> Result<Value, SerError> {
        Err(unsupported(
            "null (an absent field is skipped, never written)",
        ))
    }

    fn serialize_some<T: Serialize + ?Sized>(self, value: &T) -> Result<Value, SerError> {
        value.serialize(self)
    }

    fn serialize_unit(self) -> Result<Value, SerError> {
        Err(unsupported("null"))
    }

    fn serialize_unit_struct(self, _name: &'static str) -> Result<Value, SerError> {
        Err(unsupported("null"))
    }

    fn serialize_unit_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
    ) -> Result<Value, SerError> {
        Ok(Value::String(variant.to_owned()))
    }

    fn serialize_newtype_struct<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        value: &T,
    ) -> Result<Value, SerError> {
        value.serialize(self)
    }

    fn serialize_newtype_variant<T: Serialize + ?Sized>(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<Value, SerError> {
        Ok(Value::Object(BTreeMap::from([(
            variant.to_owned(),
            value.serialize(ValueSer)?,
        )])))
    }

    fn serialize_seq(self, len: Option<usize>) -> Result<SeqSer, SerError> {
        Ok(SeqSer(Vec::with_capacity(len.unwrap_or(0))))
    }

    fn serialize_tuple(self, len: usize) -> Result<SeqSer, SerError> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_struct(self, _name: &'static str, len: usize) -> Result<SeqSer, SerError> {
        self.serialize_seq(Some(len))
    }

    fn serialize_tuple_variant(
        self,
        _name: &'static str,
        _index: u32,
        _variant: &'static str,
        _len: usize,
    ) -> Result<Self::SerializeTupleVariant, SerError> {
        Err(unsupported("a tuple variant"))
    }

    fn serialize_map(self, _len: Option<usize>) -> Result<MapSer, SerError> {
        Ok(MapSer {
            map: BTreeMap::new(),
            key: None,
        })
    }

    fn serialize_struct(self, _name: &'static str, _len: usize) -> Result<MapSer, SerError> {
        self.serialize_map(None)
    }

    fn serialize_struct_variant(
        self,
        _name: &'static str,
        _index: u32,
        variant: &'static str,
        _len: usize,
    ) -> Result<VariantSer, SerError> {
        Ok(VariantSer {
            variant,
            map: BTreeMap::new(),
        })
    }
}

struct SeqSer(Vec<Value>);

impl ser::SerializeSeq for SeqSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), SerError> {
        self.0.push(value.serialize(ValueSer)?);
        Ok(())
    }

    fn end(self) -> Result<Value, SerError> {
        Ok(Value::Array(self.0))
    }
}

impl ser::SerializeTuple for SeqSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_element<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), SerError> {
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value, SerError> {
        ser::SerializeSeq::end(self)
    }
}

impl ser::SerializeTupleStruct for SeqSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_field<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), SerError> {
        ser::SerializeSeq::serialize_element(self, value)
    }

    fn end(self) -> Result<Value, SerError> {
        ser::SerializeSeq::end(self)
    }
}

struct MapSer {
    map: BTreeMap<String, Value>,
    key: Option<String>,
}

fn insert(map: &mut BTreeMap<String, Value>, key: String, value: Value) -> Result<(), SerError> {
    if map.contains_key(&key) {
        return Err(SerError(format!("`{key}` written twice")));
    }
    map.insert(key, value);
    Ok(())
}

impl ser::SerializeMap for MapSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_key<T: Serialize + ?Sized>(&mut self, key: &T) -> Result<(), SerError> {
        match key.serialize(ValueSer)? {
            Value::String(k) => {
                self.key = Some(k);
                Ok(())
            }
            other => Err(SerError(format!(
                "a map key must be a string, not {}",
                other.type_name()
            ))),
        }
    }

    fn serialize_value<T: Serialize + ?Sized>(&mut self, value: &T) -> Result<(), SerError> {
        let key = self
            .key
            .take()
            .ok_or_else(|| SerError("map value before its key".into()))?;
        insert(&mut self.map, key, value.serialize(ValueSer)?)
    }

    fn end(self) -> Result<Value, SerError> {
        Ok(Value::Object(self.map))
    }
}

impl ser::SerializeStruct for MapSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), SerError> {
        insert(&mut self.map, key.to_owned(), value.serialize(ValueSer)?)
    }

    fn skip_field(&mut self, _key: &'static str) -> Result<(), SerError> {
        Ok(())
    }

    fn end(self) -> Result<Value, SerError> {
        Ok(Value::Object(self.map))
    }
}

struct VariantSer {
    variant: &'static str,
    map: BTreeMap<String, Value>,
}

impl ser::SerializeStructVariant for VariantSer {
    type Ok = Value;
    type Error = SerError;

    fn serialize_field<T: Serialize + ?Sized>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<(), SerError> {
        insert(&mut self.map, key.to_owned(), value.serialize(ValueSer)?)
    }

    fn end(self) -> Result<Value, SerError> {
        Ok(Value::Object(BTreeMap::from([(
            self.variant.to_owned(),
            Value::Object(self.map),
        )])))
    }
}
