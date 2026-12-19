//! The user's saved road profile and kerb presets as seen from `GDScript`: the file they
//! live in, their names for the inspectors' menus, and saving, applying and deleting
//! them. Like `lib.rs` this only converts types and runs inside Godot, so the `GDScript`
//! unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::presets::{MAX_NAME_CHARS, MAX_PRESETS};

use crate::TrackSession;
use crate::glue::outcome;

/// Strings as a Godot array.
fn names(list: Vec<String>) -> PackedStringArray {
    list.iter().map(|n| GString::from(n.as_str())).collect()
}

/// User preset queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The longest a preset's name may be, in characters.
    #[func]
    fn preset_name_limit() -> i64 {
        MAX_NAME_CHARS as i64
    }

    /// The most presets of one kind that can be kept.
    #[func]
    fn preset_count_limit() -> i64 {
        MAX_PRESETS as i64
    }

    /// Reads the presets from the file at `path` and keeps them there. Returns why an
    /// unreadable file was set aside, or "".
    #[func]
    fn open_preset_file(&mut self, path: GString) -> GString {
        GString::from(self.session.open_preset_file(&path.to_string()).as_str())
    }

    /// The saved road profile presets' names.
    #[func]
    fn user_profile_presets(&self) -> PackedStringArray {
        names(self.session.user_profile_presets())
    }

    /// The saved kerb presets' names.
    #[func]
    fn user_kerb_presets(&self) -> PackedStringArray {
        names(self.session.user_kerb_presets())
    }

    /// Saves slice `id`'s cross-section as `name`. Returns "" or the reason.
    #[func]
    fn save_user_profile_preset(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .save_user_profile_preset(&id.to_string(), &name.to_string()),
        )
    }

    /// Gives slice `id` the saved cross-section `name`. Returns "" or the reason.
    #[func]
    fn apply_user_profile_preset(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .apply_user_profile_preset(&id.to_string(), &name.to_string()),
        )
    }

    /// Deletes the saved cross-section `name`. Returns "" or the reason.
    #[func]
    fn delete_user_profile_preset(&mut self, name: GString) -> GString {
        outcome(self.session.delete_user_profile_preset(&name.to_string()))
    }

    /// Saves kerb `id`'s width, height and look as `name`. Returns "" or the reason.
    #[func]
    fn save_user_kerb_preset(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .save_user_kerb_preset(&id.to_string(), &name.to_string()),
        )
    }

    /// Gives kerb `id` the saved preset `name`. Returns "" or the reason.
    #[func]
    fn apply_user_kerb_preset(&mut self, id: GString, name: GString) -> GString {
        outcome(
            self.session
                .apply_user_kerb_preset(&id.to_string(), &name.to_string()),
        )
    }

    /// Deletes the saved kerb preset `name`. Returns "" or the reason.
    #[func]
    fn delete_user_kerb_preset(&mut self, name: GString) -> GString {
        outcome(self.session.delete_user_kerb_preset(&name.to_string()))
    }
}
