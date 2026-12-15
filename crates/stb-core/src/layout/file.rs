//! Reads the web app's track files: `.stbtrack` app files and bare saves (TRK-9, TRK-19).

use std::fmt;

use serde::Deserialize;
use serde_json::Value;

use super::legacy::migrate_chicanes;
use super::spec::TrackSpec;

/// The envelope name of an app file.
const APP_FILE_FORMAT: &str = "stb-file";
/// The envelope name of a save.
const SAVE_FORMAT: &str = "stb-track";
/// Newest app-file version this reader understands.
const MAX_APP_FILE_VERSION: u64 = 1;
/// Newest save version this reader understands (2 added optional racing line fields).
const MAX_SAVE_VERSION: u64 = 2;
/// Largest file accepted, bytes, which bounds memory use on untrusted input.
pub const MAX_FILE_BYTES: usize = 16 * 1024 * 1024;

/// Why a track file could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// Larger than [`MAX_FILE_BYTES`].
    TooLarge,
    /// Not JSON, or a field has the wrong type; holds the parser's message.
    BadJson(String),
    /// Not a track file, or a version newer than this app; holds what was found.
    Unsupported(String),
}

impl fmt::Display for FileError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge => write!(f, "file is larger than {MAX_FILE_BYTES} bytes"),
            Self::BadJson(e) => write!(f, "not a valid track file: {e}"),
            Self::Unsupported(what) => write!(f, "unsupported track file: {what}"),
        }
    }
}

impl std::error::Error for FileError {}

/// The parts of a save this app reads.
#[derive(Deserialize)]
struct Save {
    /// The layout.
    track: TrackSpec,
}

/// Checks an envelope's `format` and `version` fields.
fn check(value: &Value, format: &str, max_version: u64) -> Result<(), FileError> {
    let version = value.get("version").and_then(Value::as_u64).unwrap_or(0);
    if (1..=max_version).contains(&version) {
        Ok(())
    } else {
        Err(FileError::Unsupported(format!(
            "{format} version {version}"
        )))
    }
}

/// Parses a `.stbtrack` app file, or a bare save, into its layout.
///
/// # Errors
/// [`FileError`] for oversized, malformed or unsupported files.
pub fn parse_track_file(text: &str) -> Result<TrackSpec, FileError> {
    if text.len() > MAX_FILE_BYTES {
        return Err(FileError::TooLarge);
    }
    let bad = |e: serde_json::Error| FileError::BadJson(e.to_string());
    let mut value: Value = serde_json::from_str(text).map_err(bad)?;
    // An app file wraps a save under `scenario`.
    if value.get("format").and_then(Value::as_str) == Some(APP_FILE_FORMAT) {
        check(&value, APP_FILE_FORMAT, MAX_APP_FILE_VERSION)?;
        value = value.get_mut("scenario").map_or(Value::Null, Value::take);
    }
    match value.get("format").and_then(Value::as_str) {
        Some(SAVE_FORMAT) => check(&value, SAVE_FORMAT, MAX_SAVE_VERSION)?,
        other => return Err(FileError::Unsupported(format!("format {other:?}"))),
    }
    // Older saves may hold chicanes, which become straights and corners (U-37).
    migrate_chicanes(&mut value);
    let save: Save = serde_json::from_value(value).map_err(bad)?;
    Ok(save.track)
}

#[cfg(test)]
mod tests;
