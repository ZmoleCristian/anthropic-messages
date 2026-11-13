use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::MessagesError;

pub trait Kinds {
    const KINDS: &'static [&'static str];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    untagged,
    try_from = "Value",
    bound(deserialize = "K: Kinds + DeserializeOwned")
)]
pub enum Open<K> {
    Known(K),
    Unknown(Value),
}

impl<K: Kinds + DeserializeOwned> TryFrom<Value> for Open<K> {
    type Error = MessagesError;

    fn try_from(value: Value) -> Result<Open<K>, MessagesError> {
        let Some(kind) = value.get("type").and_then(Value::as_str) else {
            return Err(MessagesError::Untyped(value));
        };
        let known = K::KINDS.contains(&kind);
        if known {
            return Ok(Open::Known(serde_json::from_value(value)?));
        }
        Ok(Open::Unknown(value))
    }
}
