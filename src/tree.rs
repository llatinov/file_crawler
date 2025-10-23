use crate::crawler::FileInfo;
use crate::json;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::path::MAIN_SEPARATOR;
use std::str;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Node {
    pub size: u64,
    pub name: String,
    nodes: BTreeMap<CaseInsensitiveString, Vec<Node>>,
    files: BTreeMap<CaseInsensitiveString, u64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Eq, PartialEq)]
struct CaseInsensitiveString(String);

impl Ord for CaseInsensitiveString {
    fn cmp(&self, other: &Self) -> Ordering {
        // Custom ordering: case-insensitive comparison
        self.0.to_lowercase().cmp(&other.0.to_lowercase())
    }
}

impl PartialOrd for CaseInsensitiveString {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl From<String> for CaseInsensitiveString {
    fn from(s: String) -> Self {
        CaseInsensitiveString(s)
    }
}

impl From<&str> for CaseInsensitiveString {
    fn from(s: &str) -> Self {
        CaseInsensitiveString(s.to_string())
    }
}

impl Node {
    pub fn new(name: String) -> Self {
        Node {
            size: 0,
            name,
            nodes: BTreeMap::new(),
            files: BTreeMap::new(),
        }
    }

    pub fn add_file_info(&mut self, file_info: &FileInfo) {
        let parts: Vec<&str> = file_info
            .dir
            .split(MAIN_SEPARATOR)
            .skip(1)
            .filter(|s| !s.is_empty())
            .collect();

        if parts.is_empty() {
            return;
        }

        let mut current = self;

        for (i, &part) in parts.iter().enumerate() {
            let is_last = i == parts.len() - 1;
            current.size += file_info.size;

            // Use entry API to get or create the Vec for this key
            let nodes_vec = current
                .nodes
                .entry(CaseInsensitiveString(part.to_string()))
                .or_insert_with(Vec::new);

            // If it's the last part, add the final node
            if is_last {
                if nodes_vec.len() == 0 {
                    nodes_vec.push(Node::new(part.to_string()));
                }
                nodes_vec[0].size += file_info.size;
                nodes_vec[0].files.insert(
                    CaseInsensitiveString(file_info.name.clone()),
                    file_info.size,
                );
                break;
            }

            // For intermediate directories, ensure there's a node to traverse
            if nodes_vec.is_empty() {
                nodes_vec.push(Node::new(part.to_string()));
            }

            // Get mutable reference to the first node in the vec
            current = &mut nodes_vec[0];
        }
    }
}

pub fn create_tree(file_infos: &Vec<FileInfo>) {
    let drive = file_infos[0]
        .dir
        .split(MAIN_SEPARATOR)
        .collect::<Vec<&str>>()
        .get(0)
        .unwrap()
        .to_string();

    let mut tree = Node::new(drive);

    for file_info in file_infos {
        tree.add_file_info(&file_info);
    }

    let duplicates = json::serialize(&tree).unwrap();
    let mut file = File::create("file_system.json").expect("");
    file.write_all(duplicates.as_bytes()).expect("");
}
