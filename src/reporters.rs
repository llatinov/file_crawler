use crate::FileInfo;
use crate::config::Config;
use crate::json;
use std::cmp::{Reverse, max};
use std::collections::BTreeMap;
use std::path::MAIN_SEPARATOR;

pub fn create_reports(file_infos: &Vec<FileInfo>) {
    let mut file_infos_map: BTreeMap<String, Vec<FileInfo>> = BTreeMap::new();
    let width: usize = count_digits(&file_infos);
    for file_info in file_infos {
        let key = format!("{:0>width$}-{}", file_info.size, file_info.name,);
        match file_infos_map.get_mut(&key) {
            None => {
                file_infos_map.insert(key, vec![file_info.clone()]);
            }
            Some(info) => {
                info.push(file_info.clone());
            }
        };
    }

    let config = Config::read();

    report_duplicate_files(&config, &file_infos_map);
    report_big_files(&config, &file_infos_map);
    report_zero_sized_files(&file_infos);
}

fn report_duplicate_files(config: &Config, file_infos_map: &BTreeMap<String, Vec<FileInfo>>) {
    let duplicates: BTreeMap<Reverse<String>, Vec<FileInfo>> = file_infos_map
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
        .map(|(key, value)| (Reverse(key.clone()), value.clone()))
        .collect();

    println!(
        "{} duplicated files bigger than {}bytes found",
        duplicates.len(),
        config.duplicates.min_file_size,
    );

    json::serialize_to_file(&duplicates, "duplicates.json");
}

fn report_big_files(config: &Config, file_infos_map: &BTreeMap<String, Vec<FileInfo>>) {
    let big_files: BTreeMap<Reverse<u64>, Vec<FileInfo>> = file_infos_map
        .iter()
        .filter(|entry| entry.1.len() > 0 && entry.1[0].size > config.large_files.min_file_size)
        .map(|(_, value)| (Reverse(value[0].size), value.clone()))
        .collect();
    println!(
        "{} large files bigger than {}bytes found",
        big_files.len(),
        config.large_files.min_file_size,
    );
    json::serialize_to_file(&big_files, "big_files.json");
}

fn report_zero_sized_files(file_infos: &Vec<FileInfo>) {
    let zero_sized: Vec<String> = file_infos
        .iter()
        .filter(|entry| entry.size == 0)
        .map(|entry| format!("{}{}{}", entry.dir, MAIN_SEPARATOR, entry.name))
        .collect();
    println!("{} 0 sized files found", zero_sized.len());
    json::serialize_to_file(&zero_sized, "zero_sized.json");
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
