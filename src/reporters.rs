use crate::config;
use crate::crawler::FileInfo;
use crate::json;
use std::cmp::max;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;

pub fn create_reports(file_infos: &Vec<FileInfo>) {
    let mut map: BTreeMap<String, Vec<FileInfo>> = BTreeMap::new();
    let width: usize = count_digits(&file_infos);
    for file_info in file_infos {
        let key = format!("{:0>width$}-{}", file_info.size, file_info.name,);
        match map.get_mut(&key) {
            None => {
                map.insert(key, vec![file_info.clone()]);
            }
            Some(info) => {
                info.push(file_info.clone());
            }
        };
    }

    let config = config::Config::read();

    let duplicates: BTreeMap<String, Vec<FileInfo>> = map
        .iter()
        .filter(|entry| {
            if entry.1.len() <= 1 {
                return false;
            }
            if entry.1[0].size < config.duplicates.min_file_size {
                return false;
            }

            for info in entry.1 {
                if config
                    .duplicates
                    .dir_paths_to_ignore
                    .iter()
                    .any(|ignore| info.dir.contains(ignore))
                {
                    return false;
                }
            }
            true
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    println!(
        "{} duplicated files bigger than {}bytes found",
        duplicates.len(),
        config.duplicates.min_file_size,
    );
    let duplicates = json::serialize(&duplicates).unwrap();
    let mut file = File::create("duplicates.json").expect("");
    file.write_all(duplicates.as_bytes()).expect("");

    let big_files: BTreeMap<u64, Vec<FileInfo>> = map
        .iter()
        .filter(|entry| entry.1.len() > 0 && entry.1[0].size > config.large_files.min_file_size)
        .map(|(_, value)| (value[0].size, value.clone()))
        .collect();
    println!(
        "{} large files bigger than {}bytes found",
        big_files.len(),
        config.large_files.min_file_size,
    );
    let big_files = json::serialize(&big_files).unwrap();
    let mut file = File::create("big_files.json").expect("");
    file.write_all(big_files.as_bytes()).expect("");

    let zero_sized: BTreeMap<u64, Vec<FileInfo>> = map
        .iter()
        .filter(|entry| entry.1.len() > 0 && entry.1[0].size == 0)
        .map(|(_, value)| (value[0].size, value.clone()))
        .collect();
    println!("{} 0 sized files found", zero_sized.len(),);
    let zero_sized = json::serialize(&zero_sized).unwrap();
    let mut file = File::create("zero_sized.json").expect("");
    file.write_all(zero_sized.as_bytes()).expect("");
}

fn count_digits(file_infos: &Vec<FileInfo>) -> usize {
    let mut max_size: u64 = 0;

    for file_info in file_infos {
        max_size = max(file_info.size, max_size);
    }

    if max_size == 0 {
        return 1;
    }
    (max_size as f64).log10().floor() as usize + 1
}
