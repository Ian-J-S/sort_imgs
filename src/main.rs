use clap::Parser;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::{
    files::move_sorted_files,
    utils::{Ratio, aspect_ratio},
};

mod files;
mod utils;

pub type FileList = Vec<(PathBuf, Ratio)>;
pub type Error = Box<dyn std::error::Error>;

#[derive(Parser)]
#[command(about, long_about = None)]
struct Args {
    /// Target directory to sort images in
    dir: PathBuf,
}

fn get_dirs(path: &Path) -> Result<FileList, Error> {
    let mut entries: Vec<(PathBuf, Ratio)> = WalkDir::new(path)
        .min_depth(1) // Skip parent dir
        .max_depth(1) // No subdirs
        .into_iter()
        .filter_map(|res| match res {
            Ok(e) if e.file_type().is_file() => Some(Ok(e)),
            Ok(_) => None,
            Err(err) => Some(Err(err)),
        })
        .map(|res| {
            let e = res?;
            let pathbuf = e.path().to_path_buf();
            Ok((pathbuf, aspect_ratio(e.path())?))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    entries.sort_by_key(|a| a.1);
    Ok(entries)
}

fn main() -> Result<(), Error> {
    let args = Args::parse();

    if !args.dir.is_dir() {
        eprintln!("Please enter a directory!");
        return Err("Invalid path".into());
    }

    println!("Sorting...");
    let list = get_dirs(&args.dir)?;

    println!("Moving...");
    move_sorted_files(&list)?;

    println!("\x1b[32mDone!\x1b[0m");

    Ok(())
}
