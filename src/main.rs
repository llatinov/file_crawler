mod config;
mod crawler;
mod json;
mod reporters;
mod structs;
mod tree;
use crate::config::Config;
use std::time::Instant;
use std::{env, process};
use structs::FileInfo;

fn main() {
    let now = Instant::now();

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("provide path to traverse as argument");
        process::exit(1);
    }

    let dir = args[1].clone();
    println!("crawling {:?}", dir);

    let file_infos: Vec<FileInfo> = match crawler::run(&dir) {
        Err(err) => {
            eprintln!("application error: {err}");
            process::exit(1);
        }
        Ok(infos) => infos,
    };
    let count = file_infos.len();
    if count == 0 {
        eprintln!("invalid directory: {}", dir);
        process::exit(1);
    }

    let config: Config = Config::read();
    reporters::create_reports(&config, &file_infos);
    tree::create_tree(&config, &file_infos);

    let elapsed = now.elapsed();
    println!("took {:?} to crawl {:?} with {:?}", elapsed, &dir, count)
}
