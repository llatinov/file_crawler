use crate::json;
use serde::{Deserialize, Serialize};
use std::fs;
use std::str;

#[derive(Serialize, Deserialize, Debug)]
pub struct Duplicates {
    pub min_file_size: u64,
    pub dir_paths_to_ignore: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug)]

pub struct LargeFiles {
    pub min_file_size: u64,
}

#[derive(Serialize, Deserialize, Debug)]

pub struct FileSystem {
    pub min_file_size: u64,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    pub duplicates: Duplicates,
    pub large_files: LargeFiles,
    pub file_system: FileSystem,
}

const PATH: &str = "config.json";

impl Config {
    pub fn read() -> Config {
        if fs::exists(PATH).is_ok() {
            return match fs::read(PATH) {
                Err(_) => create_default_config(),
                Ok(file) => match json::deserialize::<Config>(&file) {
                    Err(_) => create_default_config(),
                    Ok(config) => config,
                },
            };
        }
        create_default_config()
    }
}

fn create_default_config() -> Config {
    let config = Config {
        duplicates: Duplicates {
            min_file_size: 0,
            dir_paths_to_ignore: Vec::new(),
        },
        large_files: LargeFiles {
            min_file_size: 20000000u64,
        },
        file_system: FileSystem {
            min_file_size: 20000000u64,
        },
    };
    json::serialize_to_file(&config, PATH);
    config
}
