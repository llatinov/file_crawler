mod config;
mod crawler;
mod json;
mod reporters;
use crawler::FileInfo;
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

    reporters::create_reports(&file_infos);

    let elapsed = now.elapsed();
    println!("Took {:?} to crawl {:?} with {:?}", elapsed, &dir, count)
}
