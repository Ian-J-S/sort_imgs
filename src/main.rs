use clap::Parser;
use std::path::PathBuf;

use crate::{
    files::{get_dirs, move_sorted_files, unique_vals},
    utils::user_confirmation,
};

mod files;
mod utils;

pub type Error = Box<dyn std::error::Error>;

#[derive(Parser)]
#[command(about, long_about = None)]
struct Args {
    /// Target directory to sort images in
    dir: PathBuf,
}

fn main() -> Result<(), Error> {
    let args = Args::parse();

    if !args.dir.is_dir() {
        eprintln!("Please enter a directory!");
        return Err("Invalid path".into());
    }

    println!("Sorting...");
    let list = get_dirs(&args.dir)?;

    let uv = unique_vals(&list);

    if uv.is_empty() {
        return Err("No suitable images found in directory".into());
    }

    println!("Will create these subdirectories:");
    uv.iter().for_each(|v| println!("\x1b[34m  {v}/\x1b[0m"));

    if user_confirmation()? {
        println!("Moving...");
        move_sorted_files(&list)?;
        println!("\x1b[32mDone!\x1b[0m");
    } else {
        println!("\x1b[31mCancelled\x1b[0m");
    }

    Ok(())
}
