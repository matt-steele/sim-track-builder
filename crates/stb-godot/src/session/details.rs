//! The track's picker details in the session (B-09): the text fields of the Export
//! settings' "Track details" group, with their values, and setting one by its name.

use stb_core::details::DETAIL_FIELDS;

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
}

#[cfg(test)]
mod tests;
