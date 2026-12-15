//! Writing a built track folder to disk.

use std::fs;
use std::path::{Component, Path, PathBuf};

use super::error::ExportError;
use super::files::TrackFiles;

/// The path of a folder file under `root`, refusing anything that could escape it.
fn target(root: &Path, relative: &str) -> Result<PathBuf, ExportError> {
    // At least one component, and every one a plain name.
    let mut parts = Path::new(relative).components().peekable();
    let safe = parts.peek().is_some() && parts.all(|c| matches!(c, Component::Normal(_)));
    if safe {
        Ok(root.join(relative))
    } else {
        Err(ExportError::Verify(format!("unsafe path {relative}")))
    }
}

/// Writes every file under `<out_dir>/<id>/`, creating folders, and returns that folder.
///
/// # Errors
/// [`ExportError::Io`] if a file cannot be written, or [`ExportError::Verify`] for a path
/// that would leave the folder.
pub fn write_files(out_dir: &Path, files: &TrackFiles) -> Result<PathBuf, ExportError> {
    let root = target(out_dir, &files.id)?;
    for file in &files.files {
        let path = target(&root, &file.path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, &file.bytes)?;
    }
    Ok(root)
}

#[cfg(test)]
mod tests;
