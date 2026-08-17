//! Functions that involve interacting with files in some way.

use crate::{
    Error,
    utils::{Ratio, aspect_ratio},
};
use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub type FileList = Vec<(PathBuf, Ratio)>;

pub fn get_dirs(path: &Path) -> Result<FileList, Error> {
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
            let path = e.path();

            let ratio = aspect_ratio(path).map_err(|err| format!("{}: {}", path.display(), err))?;

            Ok((path.to_path_buf(), ratio))
        })
        .collect::<Result<Vec<_>, Error>>()?;
    entries.sort_by_key(|a| a.1);
    Ok(entries)
}

pub fn move_sorted_files(list: &FileList) -> Result<(), Error> {
    for (path, ratio) in list {
        let parent = path.parent().ok_or("File has no parent directory")?;
        let filename = path.file_name().ok_or("File has no filename")?;

        let ratio_dir = parent.join(ratio.to_string());
        fs::create_dir_all(&ratio_dir)?;

        let new_path = ratio_dir.join(filename);
        fs::rename(path, new_path)?;
    }

    Ok(())
}

pub fn unique_vals(list: &FileList) -> Vec<Ratio> {
    list.iter()
        .map(|t| t.1)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect()
}
