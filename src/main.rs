mod crawler;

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

    match crawler::run(&dir) {
        Err(err) => {
            eprintln!("Application error: {err}");
            process::exit(1);
        }
        _ => (),
    }

    let elapsed = now.elapsed();
    println!("Took {:?} to crawl {:?}", elapsed, &dir)
}
