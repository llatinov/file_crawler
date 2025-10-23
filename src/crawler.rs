use crate::FileInfo;
use std::io;
use std::path::{Path, PathBuf};
use std::str;
use walkdir::WalkDir;

pub fn run(dir: &str) -> Result<Vec<FileInfo>, io::Error> {
    let dir = PathBuf::from(dir);
    visit_dirs(&dir)
}

fn visit_dirs(path: &Path) -> io::Result<Vec<FileInfo>> {
    let result: Vec<FileInfo> = WalkDir::new(path)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| match entry.metadata() {
            Ok(file) => file.is_file(),
            Err(_) => false,
        })
        .map(|entry| {
            let size: u64 = match entry.metadata() {
                Ok(file) => file.len(),
                Err(_) => 0,
            };
            let name = entry.file_name().to_str().unwrap().to_string();
            let dir = match entry.path().parent() {
                None => String::from(""),
                Some(parent) => parent.to_str().unwrap().to_string(),
            };
            FileInfo { size, name, dir }
        })
        .collect();

    Ok(result)
}
