//! Lists a track folder's files without following links, with limits so a
//! wrong path (such as a whole drive) fails fast instead of walking forever.

use std::collections::BTreeSet;
use std::path::Path;

use super::load::LoadError;

/// Deepest folder nesting listed. Real tracks go two levels deep (`skins/default/`).
pub const MAX_DEPTH: usize = 8;
/// Most files a track folder may hold. Mugello has 45.
pub const MAX_FILES: usize = 10_000;

/// Every regular file under `root`, relative with `/` separators.
///
/// Symbolic links are skipped, so a link loop cannot trap the walk.
///
/// # Errors
/// [`LoadError::Io`] if a folder cannot be read, nests too deep or holds too many files.
pub(super) fn list_files(root: &Path) -> Result<BTreeSet<String>, LoadError> {
    let mut files = BTreeSet::new();
    walk(root, "", 0, &mut files)?;
    Ok(files)
}

/// Adds the files in `dir` (shown as `prefix`) to `files`, recursing into sub-folders.
fn walk(
    dir: &Path,
    prefix: &str,
    depth: usize,
    files: &mut BTreeSet<String>,
) -> Result<(), LoadError> {
    if depth > MAX_DEPTH {
        return Err(LoadError::Io(format!("{} nests too deeply", dir.display())));
    }
    let io = |e: std::io::Error| LoadError::Io(format!("{}: {e}", dir.display()));
    for entry in std::fs::read_dir(dir).map_err(io)? {
        let entry = entry.map_err(io)?;
        // file_type() does not follow links, so links are neither files nor folders here.
        let kind = entry.file_type().map_err(io)?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if kind.is_dir() {
            walk(&entry.path(), &format!("{name}/"), depth + 1, files)?;
        } else if kind.is_file() {
            files.insert(name);
            if files.len() > MAX_FILES {
                return Err(LoadError::Io(format!("more than {MAX_FILES} files")));
            }
        }
    }
    Ok(())
}
