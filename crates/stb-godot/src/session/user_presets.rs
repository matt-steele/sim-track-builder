//! The user's saved road profile and kerb presets in the session: listing them, saving
//! the selected slice or kerb under a name, applying one to the selection, and deleting
//! one. The library lives in a file the app names with [`Session::open_preset_file`];
//! every change is written at once, and a change that cannot be written is not kept.

use std::path::PathBuf;

use stb_core::presets::{KerbPreset, PresetLibrary};

use super::{Session, describe_error};

/// Where the library is kept, and what is in it now.
#[derive(Debug, Clone, Default)]
pub struct PresetStore {
    /// The file the library is written to; `None` keeps it in memory only.
    path: Option<PathBuf>,
    /// The presets.
    library: PresetLibrary,
    /// The cross-section last copied from a profile slice, ready to paste onto another.
    pub(super) clipboard: Option<stb_core::editor::ProfileShape>,
    /// Why saving is off: the file could not be read and must not be overwritten.
    locked: Option<String>,
}

impl PresetStore {
    /// Runs `change` on a copy of the library and keeps the copy only if it worked and
    /// was written to the file (when there is one).
    fn update(
        &mut self,
        change: impl FnOnce(&mut PresetLibrary) -> Result<(), String>,
    ) -> Result<(), String> {
        if let Some(reason) = &self.locked {
            return Err(reason.clone());
        }
        let mut library = self.library.clone();
        change(&mut library)?;
        if let Some(path) = &self.path {
            library.save(path)?;
        }
        self.library = library;
        Ok(())
    }
}

impl Session {
    /// Reads the presets from `path` and keeps them there from now on. Returns why an
    /// unreadable file was set aside, or an empty string.
    pub fn open_preset_file(&mut self, path: &str) -> String {
        let path = PathBuf::from(path);
        let loaded = PresetLibrary::load(&path);
        self.presets = PresetStore {
            path: Some(path),
            library: loaded.library,
            // Opening the file does not forget what was copied.
            clipboard: self.presets.clipboard.take(),
            locked: loaded
                .locked
                .then(|| loaded.note.clone().unwrap_or_default()),
        };
        loaded.note.unwrap_or_default()
    }

    /// The road profile presets' names, in the order saved.
    #[must_use]
    pub fn user_profile_presets(&self) -> Vec<String> {
        self.presets.library.profile_names()
    }

    /// The kerb presets' names, in the order saved.
    #[must_use]
    pub fn user_kerb_presets(&self) -> Vec<String> {
        self.presets.library.kerb_names()
    }

    /// Saves slice `id`'s cross-section as preset `name`, replacing one of that name.
    ///
    /// # Errors
    /// An unknown slice, a bad name, a full list or a file that cannot be written, as text.
    pub fn save_user_profile_preset(&mut self, id: &str, name: &str) -> Result<(), String> {
        let shape = self
            .slice_shape(id)
            .cloned()
            .ok_or_else(|| format!("there is no profile slice {id}"))?;
        self.presets.update(|lib| lib.save_profile(name, shape))
    }

    /// Gives slice `id` the saved cross-section `name`, as one undo step.
    ///
    /// # Errors
    /// An unknown preset or slice, or a refused edit, as text.
    pub fn apply_user_profile_preset(&mut self, id: &str, name: &str) -> Result<(), String> {
        let shape = self
            .presets
            .library
            .profile(name)
            .cloned()
            .ok_or_else(|| format!("there is no saved profile `{name}`"))?;
        let now = self.now();
        self.editor
            .set_profile_shape(id, shape, now)
            .map_err(describe_error)
    }

    /// Deletes the saved cross-section `name`.
    ///
    /// # Errors
    /// An unknown preset or a file that cannot be written, as text.
    pub fn delete_user_profile_preset(&mut self, name: &str) -> Result<(), String> {
        self.presets.update(|lib| {
            if lib.delete_profile(name) {
                Ok(())
            } else {
                Err(format!("there is no saved profile `{name}`"))
            }
        })
    }

    /// Saves kerb `id`'s width, height and look as preset `name`.
    ///
    /// # Errors
    /// An unknown kerb, a bad name, a full list or a file that cannot be written, as text.
    pub fn save_user_kerb_preset(&mut self, id: &str, name: &str) -> Result<(), String> {
        let kerb = self
            .editor
            .document()
            .kerbs()
            .iter()
            .find(|k| k.id == id)
            .ok_or_else(|| format!("there is no kerb {id}"))?;
        let preset = KerbPreset::from_kerb(name, kerb);
        self.presets.update(|lib| lib.save_kerb(preset))
    }

    /// Gives kerb `id` the saved preset `name`, as one undo step.
    ///
    /// # Errors
    /// An unknown preset or kerb, or a refused edit, as text.
    pub fn apply_user_kerb_preset(&mut self, id: &str, name: &str) -> Result<(), String> {
        let preset = self
            .presets
            .library
            .kerb(name)
            .cloned()
            .ok_or_else(|| format!("there is no saved kerb `{name}`"))?;
        let now = self.now();
        self.editor
            .apply_kerb_preset(id, &preset, now)
            .map_err(describe_error)
    }

    /// Deletes the saved kerb preset `name`.
    ///
    /// # Errors
    /// An unknown preset or a file that cannot be written, as text.
    pub fn delete_user_kerb_preset(&mut self, name: &str) -> Result<(), String> {
        self.presets.update(|lib| {
            if lib.delete_kerb(name) {
                Ok(())
            } else {
                Err(format!("there is no saved kerb `{name}`"))
            }
        })
    }
}

#[cfg(test)]
mod tests;
