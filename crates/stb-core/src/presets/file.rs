//! Reading and writing the preset library's file: a missing file is an empty library, a
//! file with unusable contents is set aside under a free name, one that cannot be read at
//! all is left alone and locks saving, and a save goes through a scratch file.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::{BAD_SUFFIX, PresetLibrary, TEMP_SUFFIX};

impl PresetLibrary {
    /// Reads the library at `path`. A missing file is an empty library. A file whose
    /// contents do not read is moved to a free `<name>.bad` name and an empty library
    /// returned with the reason. A file that cannot be read at all (permissions, a lock)
    /// is left alone and the result is `locked`, so nothing is saved over it.
    #[must_use]
    pub fn load(path: &Path) -> Loaded {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => return Loaded::fresh(None),
            // Not text (or not UTF-8): the contents are the problem, so set it aside.
            Err(e) if e.kind() == ErrorKind::InvalidData => {
                return Loaded::set_aside(path, &format!("not a preset file: {e}"));
            }
            Err(e) => {
                let note = format!(
                    "the preset file could not be read ({e}); it is left as it is and new presets will not be saved"
                );
                return Loaded {
                    note: Some(note),
                    locked: true,
                    ..Loaded::fresh(None)
                };
            }
        };
        match Self::from_json(&text) {
            Ok((library, 0)) => Loaded {
                library,
                ..Loaded::fresh(None)
            },
            Ok((library, dropped)) => Loaded {
                library,
                ..Loaded::fresh(Some(format!(
                    "{dropped} saved preset(s) could not be used and were left out; they are gone once you save again"
                )))
            },
            Err(reason) => Loaded::set_aside(path, &reason),
        }
    }

    /// Writes the library to `path` through a scratch file, so a failed write leaves the
    /// old file whole. The folder is created if need be.
    ///
    /// # Errors
    /// A sentence for the user when the file cannot be written.
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = self.to_json();
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|e| save_error(&e))?;
        }
        let scratch = with_suffix(path, TEMP_SUFFIX);
        fs::write(&scratch, text).map_err(|e| save_error(&e))?;
        fs::rename(&scratch, path).map_err(|e| save_error(&e))
    }
}

/// What reading the preset file gave.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Loaded {
    /// The presets read (empty when there were none or the file could not be used).
    pub library: PresetLibrary,
    /// Something the user should be told, if anything.
    pub note: Option<String>,
    /// The file could not be read and is untouched: saving would overwrite it.
    pub locked: bool,
}

impl Loaded {
    /// An empty library with `note`.
    fn fresh(note: Option<String>) -> Self {
        Self {
            library: PresetLibrary::default(),
            note,
            locked: false,
        }
    }

    /// Moves the unusable file at `path` to a free `.bad` name and starts empty.
    fn set_aside(path: &Path, reason: &str) -> Self {
        let aside = free_bad_name(path);
        match fs::rename(path, &aside) {
            Ok(()) => Self::fresh(Some(format!(
                "{reason}; the file was kept as {}",
                aside.display()
            ))),
            // Left in place, so saving over it would destroy it: lock instead.
            Err(e) => Self {
                note: Some(format!(
                    "{reason}; it could not be set aside ({e}), so new presets will not be saved"
                )),
                locked: true,
                ..Self::fresh(None)
            },
        }
    }
}

/// `<path>.bad`, or `<path>.bad.1`, `.bad.2`, ... for the first that is free, so an
/// earlier bad file is never replaced.
fn free_bad_name(path: &Path) -> PathBuf {
    let first = with_suffix(path, BAD_SUFFIX);
    let mut candidate = first.clone();
    let mut n = 0_u32;
    while candidate.exists() {
        n += 1;
        candidate = with_suffix(&first, &n.to_string());
    }
    candidate
}

/// A file error as the sentence shown when the presets cannot be saved.
fn save_error(error: &std::io::Error) -> String {
    format!("could not save the presets: {error}")
}

/// `path` with `suffix` added after its whole name (`presets.json.bad`).
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    PathBuf::from(name)
}

#[cfg(test)]
mod tests;
