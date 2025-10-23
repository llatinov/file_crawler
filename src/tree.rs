use crate::FileInfo;
use crate::json;
use serde::Deserialize;
use serde::ser::{Serialize, SerializeMap, SerializeStruct, Serializer};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::MAIN_SEPARATOR;
use std::str;

#[derive(Deserialize, Debug, Clone)]
pub struct Node {
    pub size: u64,
    pub name: String,
    nodes: NodesHashMap,
    files: FilesHashMap,
}

#[derive(Deserialize, Debug, Clone)]
struct NodesHashMap(HashMap<String, Vec<Node>>);

#[derive(Deserialize, Debug, Clone)]
struct FilesHashMap(HashMap<String, Node>);

impl Serialize for NodesHashMap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut keys = self
            .0
            .values()
            .into_iter()
            .flat_map(|entry| entry)
            .collect::<Vec<_>>();

        keys.sort_by(cmp_nodes_by_size_desc);

        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for key in keys {
            map.serialize_entry(&key.name, &self.0.get(&key.name).unwrap())?;
        }
        map.end()
    }
}

impl Serialize for FilesHashMap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut keys = self
            .0
            .values()
            .into_iter()
            .map(|entry| entry)
            .collect::<Vec<_>>();

        keys.sort_by(cmp_nodes_by_size_desc);

        let mut map = serializer.serialize_map(Some(self.0.len()))?;
        for key in keys {
            map.serialize_entry(&key.name, &key.size_as_string())?;
        }
        map.end()
    }
}

impl Serialize for Node {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        // 4 is the number of fields in the struct.
        let mut state = serializer.serialize_struct("Node", 4)?;
        state.serialize_field("size", &self.size_as_string())?;
        state.serialize_field("name", &self.name)?;
        if self.nodes.0.len() > 0 {
            state.serialize_field("nodes", &self.nodes)?;
        }
        if self.files.0.len() > 0 {
            state.serialize_field("files", &self.files)?;
        }
        state.end()
    }
}

impl Node {
    pub fn new(name: String, size: u64) -> Self {
        Node {
            size,
            name,
            nodes: NodesHashMap(HashMap::new()),
            files: FilesHashMap(HashMap::new()),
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
                .0
                .entry(part.to_string())
                .or_insert_with(Vec::new);

            // If it's the last part, add the final node
            if is_last {
                if nodes_vec.len() == 0 {
                    nodes_vec.push(Node::new(part.to_string(), 0));
                }
                nodes_vec[0].size += file_info.size;
                nodes_vec[0].files.0.insert(
                    file_info.name.clone(),
                    Node::new(file_info.name.clone(), file_info.size),
                );
                break;
            }

            // For intermediate directories, ensure there's a node to traverse
            if nodes_vec.is_empty() {
                nodes_vec.push(Node::new(part.to_string(), 0));
            }

            // Get mutable reference to the first node in the vec
            current = &mut nodes_vec[0];
        }
    }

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

pub fn create_tree(file_infos: &Vec<FileInfo>) {
    let drive = file_infos[0]
        .dir
        .split(MAIN_SEPARATOR)
        .collect::<Vec<&str>>()
        .get(0)
        .unwrap()
        .to_string();

    let mut tree = Node::new(drive, 0);

    for file_info in file_infos {
        tree.add_file_info(&file_info);
    }

    json::serialize_to_file(&tree, "file_system.json");
}

fn cmp_nodes_by_size_desc<'a, 'b>(a: &'a &Node, b: &'b &Node) -> Ordering {
    if a.size < b.size {
        return Ordering::Greater;
    } else if a.size > b.size {
        return Ordering::Less;
    }
    return Ordering::Equal;
}
