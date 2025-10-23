use serde::{Deserialize, Serialize};
use serde_json;
use std::fs::File;
use std::io::Write;
use std::str;

pub fn serialize_to_file<T: Serialize>(object: &T, file_path: &str) {
    let text = match serialize(object) {
        Ok(msg) => msg,
        Err(err) => {
            eprintln!("error serializing object, will save empty file: {}", err);
            String::from("")
        }
    };
    let mut file = File::create(file_path).expect("");
    match file.write_all(text.as_bytes()) {
        Ok(_) => (),
        Err(_) => {
            eprintln!("error saving to file {}", file_path);
        }
    }
}

fn serialize<T: Serialize>(object: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(object)
}

pub fn deserialize<'a, T: Deserialize<'a>>(data: &'a [u8]) -> Result<T, serde_json::Error> {
    let msg = str::from_utf8(data).unwrap();
    serde_json::from_str(msg)
}

pub fn size_as_string(size: u64) -> String {
    let units: [&'static str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    if size < 1024u64 {
        return format!("{}B", size);
    }
    let mut value = size as f64;
    let mut idx = 0usize;
    while value >= 1024.0 && idx < units.len() - 1 {
        value /= 1024.0;
        idx += 1;
    }
    // Use two decimal places for KB and above
    format!("{:.2}{}", value, units[idx])
}
