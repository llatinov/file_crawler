mod crawler;
use crawler::FileInfo;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Write;
use std::time::Instant;
use std::{env, process};

fn main() {
    let now = Instant::now();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("provide path to traverse as argument");
        process::exit(1);
    }

    let dir = args[1].clone();
    println!("Crawling {:?}", dir);

    let file_infos: Vec<FileInfo> = match crawler::run(&dir) {
        Err(err) => {
            eprintln!("Application error: {err}");
            process::exit(1);
        }
        Ok(infos) => infos,
    };

    let count = file_infos.len();
    let mut map: BTreeMap<u64, Vec<FileInfo>> = BTreeMap::new();
    for file_info in file_infos {
        let key = file_info.size;
        match map.get_mut(&key) {
            None => {
                map.insert(key, vec![file_info]);
            }
            Some(info) => {
                info.push(file_info);
            }
        };
    }

    map.retain(|_, value| value.len() > 1);
    let msg = crawler::serialize(&map);
    let mut file = File::create("duplicates.json").expect("");
    file.write_all(msg.as_bytes()).expect("");
    // println!("{msg}");
    // let _ = deserialize::<Vec<FileInfo>>(msg.as_bytes());

    let elapsed = now.elapsed();
    println!("Took {:?} to crawl {:?} with {:?}", elapsed, &dir, count)
}
