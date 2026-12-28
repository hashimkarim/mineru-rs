//! Values as people write them, in the file and in variables, where all are
//! text. What is accepted is what pydantic accepts.

use serde::de::Error;
use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::Level;

fn truth(value: &Value) -> Option<bool> {
    match value {
        Value::Bool(value) => Some(*value),
        Value::Number(value) => match value.as_f64() {
            Some(0.0) => Some(false),
            Some(1.0) => Some(true),
            _ => None,
        },
        Value::String(value) => match value.to_lowercase().as_str() {
            "1" | "on" | "t" | "true" | "y" | "yes" => Some(true),
            "0" | "off" | "f" | "false" | "n" | "no" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

fn whole(value: &Value) -> Option<i64> {
    match value {
        Value::Bool(value) => Some((*value).into()),
        Value::Number(value) => {
            value.as_i64().or_else(|| value.as_f64().filter(|v| v.fract() == 0.0).map(|v| v as i64))
        }
        Value::String(value) => {
            let value = pyext::strip(value);
            let whole =
                value.split_once('.').filter(|(_, rest)| rest.bytes().all(|b| b == b'0')).map_or(value, |v| v.0);
            if whole.starts_with('_') || whole.ends_with('_') || whole.contains("__") {
                return None;
            }
            let whole = &whole.replace('_', "");
            match whole.strip_prefix('-') {
                Some(number) => pyext::parse_int(number).map(|number| -number),
                None => pyext::parse_int(whole.strip_prefix('+').unwrap_or(whole)),
            }
        }
        _ => None,
    }
}

fn read<'de, D: Deserializer<'de>, T>(
    from: D,
    expected: &str,
    f: impl FnOnce(&Value) -> Option<T>,
) -> Result<T, D::Error> {
    let value = Value::deserialize(from)?;
    // the value may be a secret that was put at a wrong place
    f(&value).ok_or_else(|| D::Error::custom(format!("a setting must be {expected}")))
}

pub fn bool<'de, D: Deserializer<'de>>(from: D) -> Result<bool, D::Error> {
    read(from, "true or false", truth)
}

pub fn maybe_bool<'de, D: Deserializer<'de>>(from: D) -> Result<Option<bool>, D::Error> {
    read(from, "true or false", |value| if value.is_null() { Some(None) } else { truth(value).map(Some) })
}

pub fn int<'de, D: Deserializer<'de>>(from: D) -> Result<i64, D::Error> {
    read(from, "a whole number", whole)
}

pub fn natural<'de, D: Deserializer<'de>>(from: D) -> Result<u32, D::Error> {
    read(from, "a whole number that is not negative", |value| whole(value)?.try_into().ok())
}

pub fn positive<'de, D: Deserializer<'de>>(from: D) -> Result<u32, D::Error> {
    read(from, "a positive whole number", |value| whole(value)?.try_into().ok().filter(|number| *number > 0))
}

/// The same, but not `true` for 1.
pub fn count<'de, D: Deserializer<'de>>(from: D) -> Result<u32, D::Error> {
    read(from, "a positive whole number", |value| {
        let number = whole(value).filter(|_| !value.is_boolean())?;
        number.try_into().ok().filter(|number| *number > 0)
    })
}

/// A number from 0 to 1.
pub fn share<'de, D: Deserializer<'de>>(from: D) -> Result<f64, D::Error> {
    read(from, "a number from 0 to 1", |value| {
        let number = match value {
            Value::Bool(value) => f64::from(u8::from(*value)),
            Value::Number(value) => value.as_f64()?,
            Value::String(value) => pyext::strip(value).parse().ok()?,
            _ => return None,
        };
        (0.0..=1.0).contains(&number).then_some(number)
    })
}

fn named_level(value: &Value) -> Option<Level> {
    Level::named(&pyext::strip(value.as_str()?).to_lowercase())
}

pub fn level<'de, D: Deserializer<'de>>(from: D) -> Result<Level, D::Error> {
    read(from, "a level such as info", named_level)
}

pub fn maybe_level<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Level>, D::Error> {
    read(from, "a level such as info", |value| if value.is_null() { Some(None) } else { named_level(value).map(Some) })
}

pub mod switch {
    use serde::{Deserializer, Serializer};

    use crate::Switch;

    pub fn serialize<S: Serializer>(switch: &Switch, to: S) -> Result<S::Ok, S::Error> {
        match switch {
            Switch::Auto => to.serialize_str("auto"),
            Switch::Is(value) => to.serialize_bool(*value),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Switch, D::Error> {
        super::read(from, "auto, true or false", |value| {
            if value == "auto" { Some(Switch::Auto) } else { super::truth(value).map(Switch::Is) }
        })
    }
}
