//! The editable text details of a track and how the UI lists them.

/// One editable detail: its save name, label and a hint of what to type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailField {
    /// Save name, passed back to [`TrackDetails::set`].
    pub name: &'static str,
    /// Label for the UI.
    pub label: &'static str,
    /// Greyed-out text shown while the field is empty, saying what it falls back to.
    pub hint: &'static str,
    /// True for the one field that may run over several lines.
    pub multiline: bool,
}

/// Every detail the user can edit, in the order the UI lists them.
pub const DETAIL_FIELDS: [DetailField; 7] = [
    DetailField {
        name: "displayName",
        label: "Display name",
        hint: "The file's name",
        multiline: false,
    },
    DetailField {
        name: "country",
        label: "Country",
        hint: "Unknown",
        multiline: false,
    },
    DetailField {
        name: "city",
        label: "City",
        hint: "Unknown",
        multiline: false,
    },
    DetailField {
        name: "description",
        label: "Description",
        hint: "Track made with Sim Track Builder",
        multiline: true,
    },
    DetailField {
        name: "tags",
        label: "Tags (comma separated)",
        hint: "circuit",
        multiline: false,
    },
    DetailField {
        name: "author",
        label: "Author",
        hint: "Left out",
        multiline: false,
    },
    DetailField {
        name: "version",
        label: "Version",
        hint: "Left out",
        multiline: false,
    },
];
