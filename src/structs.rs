use serde::Deserialize;
use serde::ser::{Serialize, SerializeStruct, Serializer};
use std::str;

#[derive(Deserialize, Debug, Clone)]
pub struct FileInfo {
    pub size: u64,
    pub name: String,
    pub dir: String,
}

impl FileInfo {
    pub fn size_as_string(&self) -> String {
        let units = ["B", "KB", "MB", "GB", "TB", "PB"];
        if self.size < 1024u64 {
            return format!("{}B", self.size);
        }
        let mut value = self.size as f64;
        let mut idx = 0usize;
        while value >= 1024.0 && idx < units.len() - 1 {
            value /= 1024.0;
            idx += 1;
        }
        // Use two decimal places for KB and above
        format!("{:.2}{}", value, units[idx])
    }
}

impl Serialize for FileInfo {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // 4 is the number of fields in the struct.
        let mut state = serializer.serialize_struct("Node", 4)?;
        state.serialize_field("size", &self.size_as_string())?;
        state.serialize_field("name", &self.name)?;
        state.serialize_field("dir", &self.dir)?;
        state.end()
    }
}
