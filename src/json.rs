use serde::{Deserialize, Serialize};
use serde_json;
use std::str;

pub fn serialize<T: Serialize>(object: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(object)
}

pub fn deserialize<'a, T: Deserialize<'a>>(data: &'a [u8]) -> Result<T, serde_json::Error> {
    let msg = str::from_utf8(data).unwrap();
    serde_json::from_str(msg)
}
