//! The track's picker details in the session (B-09): the text fields of the Export
//! settings' "Track details" group, with their values, and setting one by its name.

use stb_core::biome::{AUTO_HINT, BIOME_KEY, BIOME_NAMES, is_unsupported, unsupported_notice};
use stb_core::details::{
    BOUNDARY_WALL_KEY, DETAIL_FIELDS, EXPORT_FOLDER_KEY, EXPORT_ID_KEY, SWITCH_OFF, SWITCH_ON,
};

use stb_core::performance::reserve::budget_summary;
use stb_core::performance::{
    DEFAULT_PRESET, OVERRIDE_FIELDS, PERFORMANCE_PRESET_KEY, PRESET_NAMES, PerformanceOverrides,
};

use super::{Session, describe_error};

/// One text field of the details group, with its value now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailRow {
    /// Save name, passed back to [`Session::set_track_detail`].
    pub name: &'static str,
    /// Label for the UI.
    pub label: &'static str,
    /// What the track gets while the field is empty.
    pub hint: &'static str,
    /// True when the text may run over several lines.
    pub multiline: bool,
    /// The text now.
    pub value: String,
}

/// One custom performance override, with its value now (empty when not set).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverrideRow {
    /// Save name, passed to [`Session::set_track_detail`].
    pub name: &'static str,
    /// Label for the UI.
    pub label: &'static str,
    /// What the track gets while the field is empty.
    pub hint: &'static str,
    /// Smallest value.
    pub min: u32,
    /// Largest value.
    pub max: u32,
    /// The number now, or empty.
    pub value: String,
}

impl Session {
    /// Every detail field with its value, in the order the UI lists them.
    #[must_use]
    pub fn track_detail_rows(&self) -> Vec<DetailRow> {
        let details = self.editor.document().details();
        DETAIL_FIELDS
            .iter()
            .map(|f| DetailRow {
                name: f.name,
                label: f.label,
                hint: f.hint,
                multiline: f.multiline,
                value: details.get(f.name).unwrap_or_default(),
            })
            .collect()
    }

    /// Sets the detail `name` (a `name` from [`Session::track_detail_rows`]) to `text`.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_track_detail(&mut self, name: &str, text: &str) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_detail(name, text, now)
            .map_err(describe_error)
    }

    /// Whether the export puts a wall round the edge of the land (T-091).
    #[must_use]
    pub fn boundary_wall(&self) -> bool {
        let details = self.editor.document().details();
        details.get(BOUNDARY_WALL_KEY).is_ok_and(|v| v == SWITCH_ON)
    }

    /// Turns the boundary wall on or off; one undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_boundary_wall(&mut self, on: bool) -> Result<(), String> {
        let text = if on { SWITCH_ON } else { SWITCH_OFF };
        self.set_track_detail(BOUNDARY_WALL_KEY, text)
    }

    /// The biome names a track can pick, after Auto, in picker order.
    #[must_use]
    pub fn biomes(&self) -> Vec<&'static str> {
        BIOME_NAMES.to_vec()
    }

    /// The biome the track is saved with; empty is Auto.
    #[must_use]
    pub fn biome(&self) -> String {
        let details = self.editor.document().details();
        details.get(BIOME_KEY).unwrap_or_default()
    }

    /// Picks the biome (empty for Auto); one undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_biome(&mut self, name: &str) -> Result<(), String> {
        self.set_track_detail(BIOME_KEY, name)
    }

    /// What the picker says under itself: the notice when the save carries a biome this
    /// build has no pack for, else what Auto does.
    #[must_use]
    pub fn biome_note(&self) -> String {
        let saved = self.biome();
        if is_unsupported(&saved) {
            unsupported_notice(&saved)
        } else {
            AUTO_HINT.to_owned()
        }
    }

    /// The performance preset names the export can be built for, lightest first.
    #[must_use]
    pub fn performance_presets(&self) -> Vec<&'static str> {
        PRESET_NAMES.to_vec()
    }

    /// The performance preset the export is built for now.
    #[must_use]
    pub fn performance_preset(&self) -> String {
        let details = self.editor.document().details();
        details.get(PERFORMANCE_PRESET_KEY).unwrap_or_default()
    }

    /// Picks the performance preset; one undo step.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn set_performance_preset(&mut self, name: &str) -> Result<(), String> {
        self.set_track_detail(PERFORMANCE_PRESET_KEY, name)
    }

    /// The custom performance overrides with their values, in display order.
    #[must_use]
    pub fn performance_override_rows(&self) -> Vec<OverrideRow> {
        let details = self.editor.document().details();
        OVERRIDE_FIELDS
            .iter()
            .map(|f| OverrideRow {
                name: f.name,
                label: f.label,
                hint: f.hint,
                min: f.min,
                max: f.max,
                value: details.get(f.name).unwrap_or_default(),
            })
            .collect()
    }

    /// What the track may use of the export's budget now: the preset's cap (or the
    /// track's override of it) less the cars' reserve, as a sentence for the UI.
    #[must_use]
    pub fn performance_budget_summary(&self) -> String {
        // Step 1: the overrides the track holds, read back through the same checks.
        let details = self.editor.document().details();
        let mut overrides = PerformanceOverrides::default();
        for field in &OVERRIDE_FIELDS {
            let text = details.get(field.name).unwrap_or_default();
            // why: a value the editor refused is never saved, so a failure is only an empty box.
            let _ = overrides.set(field.name, &text);
        }
        // Step 2: the picked preset, or the default before one is picked.
        let preset = self.performance_preset();
        let name = if preset.is_empty() {
            DEFAULT_PRESET
        } else {
            &preset
        };
        budget_summary(name, &overrides).unwrap_or_default()
    }

    /// The track id and folder the track's last export used, saved with the track
    /// (T-152); each is empty before the first export.
    #[must_use]
    pub fn export_target(&self) -> (String, String) {
        let details = self.editor.document().details();
        (
            details.get(EXPORT_ID_KEY).unwrap_or_default(),
            details.get(EXPORT_FOLDER_KEY).unwrap_or_default(),
        )
    }

    /// Remembers `id` and `folder` as where this track exports to, so a re-export
    /// after reopening the file reuses them. Not an edit: no undo step, and it does
    /// not make the track count as unsaved (it goes into the file with the next save).
    ///
    /// # Errors
    /// The reason, as text for the UI, when either is too long.
    pub fn set_export_target(&mut self, id: &str, folder: &str) -> Result<(), String> {
        self.editor
            .set_export_target(id, folder)
            .map_err(describe_error)?;
        // The saved copy gets it too, so remembering a target never looks like an edit.
        self.saved
            .set_export_target(id, folder)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
