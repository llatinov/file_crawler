use crate::json;
use serde::Deserialize;
use serde::ser::{Serialize, SerializeStruct, Serializer};
use std::str;

#[derive(Deserialize, Debug, Clone)]
pub struct FileInfo {
    pub size: u64,
    pub name: String,
    pub dir: String,
}

impl Serialize for FileInfo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // 4 is the number of fields in the struct.
        let mut state = serializer.serialize_struct("Node", 4)?;
        state.serialize_field("size", &json::size_as_string(self.size))?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("dir", &self.dir)?;
        state.end()
    }
}
