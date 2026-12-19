//! The user's own presets for road profile cross-sections and kerbs, kept in one small
//! JSON file on the user's machine so they carry over between tracks and sessions.
//!
//! The library is engine-free: the app passes in the file's path and gets back names to
//! list and shapes to apply. A missing file is an empty library; a file that does not
//! read is moved aside (`.bad`) so the next save cannot destroy what the user may want
//! to repair by hand.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::editor::ProfileShape;
use crate::kerb::{Kerb, KerbLook, KerbProfile, MAX_HEIGHT_M, MAX_WIDTH_M, MIN_WIDTH_M};

/// Version written into the file, so a later change to its layout can be told apart.
pub const LIBRARY_VERSION: u32 = 1;
/// Longest a preset's name may be, in characters.
pub const MAX_NAME_CHARS: usize = 40;
/// Most presets of each kind the library keeps, which bounds the file and the menus.
pub const MAX_PRESETS: usize = 64;
/// Suffix a file that would not read is renamed with.
pub const BAD_SUFFIX: &str = "bad";
/// Suffix of the scratch file a save is written to before it replaces the real one.
const TEMP_SUFFIX: &str = "tmp";

/// A road profile cross-section the user saved under a name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileEntry {
    /// The name it is listed and found by.
    pub name: String,
    /// Its points and pivot.
    #[serde(flatten)]
    pub shape: ProfileShape,
}

/// A kerb's cross-section and look the user saved under a name. Where the kerb sits
/// (its side and ends) is not part of it, so a preset applies to any kerb.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KerbPreset {
    /// The name it is listed and found by.
    pub name: String,
    /// The preset profile the shape started from, or `custom`.
    pub profile: KerbProfile,
    /// Width out from the road edge, metres.
    pub width_m: f64,
    /// Highest rise above the road, metres.
    pub height_m: f64,
    /// Edited points, ribs and colours.
    #[serde(flatten)]
    pub look: KerbLook,
}

impl KerbPreset {
    /// What `kerb` looks like, saved as `name` (its place on the track is left out).
    #[must_use]
    pub fn from_kerb(name: &str, kerb: &Kerb) -> Self {
        Self {
            name: name.to_owned(),
            profile: kerb.profile,
            width_m: kerb.width_m,
            height_m: kerb.height_m,
            look: kerb.look.clone(),
        }
    }

    /// Checks the numbers the same way a kerb's are checked.
    ///
    /// # Errors
    /// A sentence for the user naming what is out of range.
    pub fn check(&self) -> Result<(), String> {
        if !(MIN_WIDTH_M..=MAX_WIDTH_M).contains(&self.width_m) {
            return Err(format!(
                "a kerb's width must be {MIN_WIDTH_M} to {MAX_WIDTH_M} m"
            ));
        }
        if !(0.0..=MAX_HEIGHT_M).contains(&self.height_m) {
            return Err(format!("a kerb's height must be 0 to {MAX_HEIGHT_M} m"));
        }
        self.look.check()
    }
}

/// Every preset the user has saved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PresetLibrary {
    /// See [`LIBRARY_VERSION`].
    pub version: u32,
    /// Road profile presets, in the order saved.
    #[serde(default)]
    pub profiles: Vec<ProfileEntry>,
    /// Kerb presets, in the order saved.
    #[serde(default)]
    pub kerbs: Vec<KerbPreset>,
}

impl Default for PresetLibrary {
    /// An empty library.
    fn default() -> Self {
        Self {
            version: LIBRARY_VERSION,
            profiles: Vec::new(),
            kerbs: Vec::new(),
        }
    }
}

/// `name` trimmed, ready to be used as a preset's name.
///
/// # Errors
/// A sentence for the user when it is empty or longer than [`MAX_NAME_CHARS`].
pub fn clean_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("give the preset a name".to_owned());
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(format!(
            "a preset's name can have at most {MAX_NAME_CHARS} characters"
        ));
    }
    Ok(name.to_owned())
}

/// Whether two names are the same preset (names ignore case).
fn same_name(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

/// Something saved under a name.
trait Named {
    /// The name it is listed and found by.
    fn name(&self) -> &str;
}

impl Named for ProfileEntry {
    /// The preset's name.
    fn name(&self) -> &str {
        &self.name
    }
}

impl Named for KerbPreset {
    /// The preset's name.
    fn name(&self) -> &str {
        &self.name
    }
}

/// Puts `item` in `list` over any entry with the same name, or at the end if there is room.
fn upsert<T: Named>(list: &mut Vec<T>, item: T) -> Result<(), String> {
    let found = list.iter().position(|e| same_name(e.name(), item.name()));
    match found {
        Some(index) => list[index] = item,
        None if list.len() >= MAX_PRESETS => {
            return Err(format!(
                "you can keep at most {MAX_PRESETS} presets of one kind; delete one first"
            ));
        }
        None => list.push(item),
    }
    Ok(())
}

/// Removes the entry named `name` from `list`; whether there was one.
fn remove_named<T: Named>(list: &mut Vec<T>, name: &str) -> bool {
    let before = list.len();
    list.retain(|e| !same_name(e.name(), name));
    list.len() != before
}

impl PresetLibrary {
    /// The road profile presets' names, in the order saved.
    #[must_use]
    pub fn profile_names(&self) -> Vec<String> {
        self.profiles.iter().map(|e| e.name.clone()).collect()
    }

    /// The kerb presets' names, in the order saved.
    #[must_use]
    pub fn kerb_names(&self) -> Vec<String> {
        self.kerbs.iter().map(|e| e.name.clone()).collect()
    }

    /// The road profile preset called `name`.
    #[must_use]
    pub fn profile(&self, name: &str) -> Option<&ProfileShape> {
        let found = self.profiles.iter().find(|e| same_name(&e.name, name));
        found.map(|e| &e.shape)
    }

    /// The kerb preset called `name`.
    #[must_use]
    pub fn kerb(&self, name: &str) -> Option<&KerbPreset> {
        self.kerbs.iter().find(|e| same_name(&e.name, name))
    }

    /// Saves `shape` as `name`, replacing a preset of that name.
    ///
    /// # Errors
    /// A sentence for the user: a bad name, a shape that does not build, or a full list.
    pub fn save_profile(&mut self, name: &str, shape: ProfileShape) -> Result<(), String> {
        let name = clean_name(name)?;
        if !shape.is_valid() {
            return Err("that profile shape is not valid".to_owned());
        }
        upsert(&mut self.profiles, ProfileEntry { name, shape })
    }

    /// Saves `preset` under its own name, replacing one of that name.
    ///
    /// # Errors
    /// A sentence for the user: a bad name, numbers out of range, or a full list.
    pub fn save_kerb(&mut self, mut preset: KerbPreset) -> Result<(), String> {
        preset.name = clean_name(&preset.name)?;
        preset.check()?;
        upsert(&mut self.kerbs, preset)
    }

    /// Deletes the road profile preset called `name`; whether there was one.
    pub fn delete_profile(&mut self, name: &str) -> bool {
        remove_named(&mut self.profiles, name)
    }

    /// Deletes the kerb preset called `name`; whether there was one.
    pub fn delete_kerb(&mut self, name: &str) -> bool {
        remove_named(&mut self.kerbs, name)
    }

    /// Drops entries that would not apply (a hand edit gone wrong) and any past the
    /// limit; returns how many were dropped.
    fn tidy(&mut self) -> usize {
        let before = self.profiles.len() + self.kerbs.len();
        self.profiles
            .retain(|e| clean_name(&e.name).is_ok() && e.shape.is_valid());
        self.kerbs
            .retain(|e| clean_name(&e.name).is_ok() && e.check().is_ok());
        self.profiles.truncate(MAX_PRESETS);
        self.kerbs.truncate(MAX_PRESETS);
        before - self.profiles.len() - self.kerbs.len()
    }

    /// The library as pretty JSON text. These types always serialize, so the empty text
    /// a failure would give is never seen.
    #[must_use]
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Reads a library from JSON text and tidies it; also returns how many entries
    /// were dropped.
    ///
    /// # Errors
    /// A sentence for the user when the text is not a library of a version we know.
    pub fn from_json(text: &str) -> Result<(Self, usize), String> {
        let mut library: Self =
            serde_json::from_str(text).map_err(|e| format!("not a preset file: {e}"))?;
        if library.version > LIBRARY_VERSION {
            return Err(format!(
                "the preset file is version {}, newer than this app reads ({LIBRARY_VERSION})",
                library.version
            ));
        }
        let dropped = library.tidy();
        Ok((library, dropped))
    }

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
        let note = match fs::rename(path, &aside) {
            Ok(()) => format!("{reason}; the file was kept as {}", aside.display()),
            Err(e) => format!("{reason}; it could not be set aside ({e})"),
        };
        Self::fresh(Some(note))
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
