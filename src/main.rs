use clap::Parser;
use image::image_dimensions;
use num_rational::Ratio;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

type Error = Box<dyn std::error::Error>;

#[derive(Parser)]
#[command(about, long_about = None)]
struct Args {
    /// Target directory to sort images in
    dir: PathBuf,
}

fn aspect_ratio(path: &Path) -> Result<Ratio<u32>, Error> {
    let p = PathBuf::from(path);
    let (h, w) = image_dimensions(p)?;
    Ok(Ratio::new(w, h))
}

fn get_dirs(path: &Path) -> Result<Vec<(PathBuf, Ratio<u32>)>, Error> {
    let mut entries: Vec<(PathBuf, Ratio<u32>)> = WalkDir::new(path)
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

    let list = get_dirs(&args.dir)?;

    for item in list {
        println!("{:?}", item);
    }

    Ok(())
}
