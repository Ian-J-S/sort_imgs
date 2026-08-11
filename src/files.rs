//! Functions that involve interacting with files in some way.

use crate::{Error, FileList};
use std::fs;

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
