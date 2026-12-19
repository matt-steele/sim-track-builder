//! The track's picker details (B-09): the name, place, description, tags, author and
//! version that `ui/ui_track.json` shows in AC's track list. They are saved with the
//! track so each export of the same track carries them.
//!
//! Every field is text. Empty means "not set": the display name then falls back to
//! the file's name, the tags to [`DEFAULT_TAGS`], the country and city to the
//! exporter's placeholder, and the author and version are left out of the file.

use serde::{Deserialize, Serialize};

use crate::export::ExportSpec;
use crate::performance::{
    DEFAULT_PRESET, OverrideError, PERFORMANCE_PRESET_KEY, PerformanceOverrides, override_field,
    parse_preset,
};

/// Longest any one text may be, in characters (keeps `ui_track.json` readable in the picker).
pub const MAX_TEXT_CHARS: usize = 500;
/// Most tags a track may carry.
pub const MAX_TAGS: usize = 12;
/// Longest one tag may be, in characters.
pub const MAX_TAG_CHARS: usize = 32;
/// The tags a track gets when none are set: AC's picker groups closed circuits by this one.
pub const DEFAULT_TAGS: [&str; 1] = ["circuit"];
/// What separates tags in the text the user types.
pub const TAG_SEPARATOR: char = ',';

/// Save name of the track id the last export used. Not an editable picker field (it is
/// not in [`DETAIL_FIELDS`]); it is kept here so it is saved with the track (T-152).
pub const EXPORT_ID_KEY: &str = "exportId";
/// Save name of the folder the last export went into; see [`EXPORT_ID_KEY`].
pub const EXPORT_FOLDER_KEY: &str = "exportFolder";

/// Save name of the switch for the boundary wall round the land (T-091). Not a text
/// field of the picker: it reads and writes [`SWITCH_ON`] or [`SWITCH_OFF`].
pub const BOUNDARY_WALL_KEY: &str = "boundaryWall";
/// The text of a switch that is on.
pub const SWITCH_ON: &str = "on";
/// The text of a switch that is off.
pub const SWITCH_OFF: &str = "off";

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

/// Why a detail could not be set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DetailError {
    /// There is no detail with this save name.
    Unknown(String),
    /// A text is longer than [`MAX_TEXT_CHARS`].
    TooLong(&'static str),
    /// More than [`MAX_TAGS`] tags, or one longer than [`MAX_TAG_CHARS`].
    BadTags,
    /// A switch was set to something other than [`SWITCH_ON`] or [`SWITCH_OFF`].
    BadSwitch,
    /// A performance preset that is not one of [`crate::performance::PRESET_NAMES`].
    BadPreset,
    /// A performance override that is not a whole number in its range.
    BadOverride(OverrideError),
}

impl std::fmt::Display for DetailError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "the track has no detail `{name}`"),
            Self::TooLong(label) => write!(f, "{label} is longer than {MAX_TEXT_CHARS} characters"),
            Self::BadPreset => write!(f, "the preset is low, medium or high"),
            Self::BadOverride(error) => write!(f, "{error}"),
            Self::BadSwitch => write!(f, "a switch is either {SWITCH_ON} or {SWITCH_OFF}"),
            Self::BadTags => write!(
                f,
                "use at most {MAX_TAGS} tags of up to {MAX_TAG_CHARS} characters each"
            ),
        }
    }
}

impl std::error::Error for DetailError {}

/// The details of one track. `Default` is every field empty.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TrackDetails {
    /// Name shown in the track picker; empty uses the file's name.
    pub display_name: String,
    /// Country shown in the picker.
    pub country: String,
    /// City shown in the picker.
    pub city: String,
    /// One-line description.
    pub description: String,
    /// Picker tags, in the order typed.
    pub tags: Vec<String>,
    /// Who made the track.
    pub author: String,
    /// The track's own version text, such as `1.0`.
    pub version: String,
    /// The track id (folder name) the last export used; empty before one (T-152).
    pub export_id: String,
    /// The folder the last export went into; empty before one (T-152).
    pub export_folder: String,
    /// Whether the export leaves out the boundary wall round the land (T-091); it has one by default.
    pub no_boundary_wall: bool,
    /// The export performance preset; empty means [`DEFAULT_PRESET`].
    pub performance_preset: String,
    /// The custom overrides of the preset's numbers; none set means the preset's own.
    pub performance_overrides: PerformanceOverrides,
}

/// The label of the detail called `name`, for messages.
fn label_of(name: &str) -> &'static str {
    DETAIL_FIELDS
        .iter()
        .find(|f| f.name == name)
        .map_or("The text", |f| f.label)
}

/// The text of a switch that is `on`.
fn switch_text(on: bool) -> &'static str {
    if on { SWITCH_ON } else { SWITCH_OFF }
}

/// Reads a switch's text.
fn parse_switch(text: &str) -> Result<bool, DetailError> {
    match text {
        SWITCH_ON => Ok(true),
        SWITCH_OFF => Ok(false),
        _ => Err(DetailError::BadSwitch),
    }
}

/// Splits typed tag text into trimmed, non-empty tags without repeats.
fn parse_tags(text: &str) -> Result<Vec<String>, DetailError> {
    let mut tags: Vec<String> = Vec::new();
    for raw in text.split(TAG_SEPARATOR) {
        let tag = raw.trim();
        if tag.is_empty() || tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
            continue;
        }
        if tag.chars().count() > MAX_TAG_CHARS {
            return Err(DetailError::BadTags);
        }
        tags.push(tag.to_owned());
    }
    if tags.len() > MAX_TAGS {
        return Err(DetailError::BadTags);
    }
    Ok(tags)
}

impl TrackDetails {
    /// The text of the detail called `name` as the UI shows it (tags joined by commas).
    ///
    /// # Errors
    /// [`DetailError::Unknown`] for a name that is not in [`DETAIL_FIELDS`].
    pub fn get(&self, name: &str) -> Result<String, DetailError> {
        Ok(match name {
            "displayName" => self.display_name.clone(),
            "country" => self.country.clone(),
            "city" => self.city.clone(),
            "description" => self.description.clone(),
            "tags" => self.tags.join(&format!("{TAG_SEPARATOR} ")),
            "author" => self.author.clone(),
            "version" => self.version.clone(),
            EXPORT_ID_KEY => self.export_id.clone(),
            EXPORT_FOLDER_KEY => self.export_folder.clone(),
            BOUNDARY_WALL_KEY => switch_text(!self.no_boundary_wall).to_owned(),
            PERFORMANCE_PRESET_KEY => self.preset_name().to_owned(),
            other if override_field(other).is_some() => self
                .performance_overrides
                .get(other)
                .map_err(DetailError::BadOverride)?,
            other => return Err(DetailError::Unknown(other.to_owned())),
        })
    }

    /// Sets the detail called `name` to `text` (trimmed). Nothing changes on an error.
    ///
    /// # Errors
    /// [`DetailError`] for an unknown name, a text that is too long, or bad tags.
    pub fn set(&mut self, name: &str, text: &str) -> Result<(), DetailError> {
        let text = text.trim();
        if text.chars().count() > MAX_TEXT_CHARS {
            return Err(DetailError::TooLong(label_of(name)));
        }
        let slot = match name {
            "displayName" => &mut self.display_name,
            "country" => &mut self.country,
            "city" => &mut self.city,
            "description" => &mut self.description,
            "author" => &mut self.author,
            "version" => &mut self.version,
            EXPORT_ID_KEY => &mut self.export_id,
            EXPORT_FOLDER_KEY => &mut self.export_folder,
            "tags" => {
                self.tags = parse_tags(text)?;
                return Ok(());
            }
            BOUNDARY_WALL_KEY => {
                self.no_boundary_wall = !parse_switch(text)?;
                return Ok(());
            }
            PERFORMANCE_PRESET_KEY => {
                self.set_preset(text)?;
                return Ok(());
            }
            other if override_field(other).is_some() => {
                self.performance_overrides
                    .set(other, text)
                    .map_err(DetailError::BadOverride)?;
                return Ok(());
            }
            other => return Err(DetailError::Unknown(other.to_owned())),
        };
        text.clone_into(slot);
        Ok(())
    }

    /// The performance preset the export is built for.
    #[must_use]
    pub fn preset_name(&self) -> &str {
        if self.performance_preset.is_empty() {
            DEFAULT_PRESET
        } else {
            &self.performance_preset
        }
    }

    /// Picks the performance preset `text` names. The default is kept as empty, so a
    /// track that never chose one saves nothing.
    fn set_preset(&mut self, text: &str) -> Result<(), DetailError> {
        let name = parse_preset(text).ok_or(DetailError::BadPreset)?;
        self.performance_preset = if name == DEFAULT_PRESET {
            String::new()
        } else {
            name.to_owned()
        };
        Ok(())
    }

    /// True when every field is empty, so a save needs not hold them.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// `spec` with every set detail in place of the exporter's default. An empty
    /// display name keeps the one already in `spec` (the file's name).
    #[must_use]
    pub fn apply(&self, spec: &ExportSpec) -> ExportSpec {
        let mut spec = spec.clone();
        // Only set fields replace defaults, so an untouched track exports as before.
        let overrides = [
            (&self.display_name, &mut spec.display_name),
            (&self.country, &mut spec.country),
            (&self.city, &mut spec.city),
            (&self.description, &mut spec.description),
        ];
        for (text, slot) in overrides {
            if !text.is_empty() {
                text.clone_into(slot);
            }
        }
        if !self.tags.is_empty() {
            spec.tags.clone_from(&self.tags);
        }
        spec.author.clone_from(&self.author);
        spec.version.clone_from(&self.version);
        spec
    }
}

#[cfg(test)]
mod tests;
