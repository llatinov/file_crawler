use dpc_pariter::IteratorExt;
use std::io;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

pub fn run(dir: &String) -> Result<(), io::Error> {
    let dir = PathBuf::from(dir);
    visit_dirs(&dir)
}

fn calculate_sha256(path: &DirEntry) -> io::Result<()> {
    println!(
        "{:?}, {:?}, {:?}",
        path.metadata()?.len(),
        path.file_name(),
        path.path().parent().expect("")
    );
    Ok(())
}

fn visit_dirs(dir: &Path) -> io::Result<()> {
    WalkDir::new(dir)
        .into_iter()
        .filter_map(Result::ok)
        .parallel_map_custom(
            |o| o.threads(16),
            |entry| {
                if entry.metadata().unwrap().is_file() {
                    match calculate_sha256(&entry) {
                        Err(err) => println!("Problem with file {:?}: {}", entry, err),
                        _ => (),
                    }
                }
            },
        )
        .for_each(drop);

    Ok(())
}
