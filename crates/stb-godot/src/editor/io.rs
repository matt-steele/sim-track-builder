//! Reading and writing track files. Saves use the web app's `stb-track` format,
//! so a layout made here opens in the web app and the other way round (TRK-9).

use std::path::Path;

use serde_json::{Value, json};
use stb_core::layout::{MAX_FILE_BYTES, TrackSpec, parse_track_file};

/// The save format's name.
const SAVE_FORMAT: &str = "stb-track";
/// The save format version written (2 is the web app's current one).
const SAVE_VERSION: u64 = 2;

/// Reads a `.stbtrack` app file or save.
///
/// # Errors
/// The reason the text is not a track file, for the UI.
pub fn load_text(text: &str) -> Result<TrackSpec, String> {
    parse_track_file(text).map_err(describe)
}

/// Writes a layout as a save. Elements get the ids `e1`, `e2`, ... that the web app needs.
#[must_use]
pub fn save_text(track: &TrackSpec) -> String {
    let mut body = serde_json::to_value(track).unwrap_or(Value::Null);
    if let Some(elements) = body.get_mut("elements").and_then(Value::as_array_mut) {
        for (i, element) in elements.iter_mut().enumerate() {
            if let Some(map) = element.as_object_mut() {
                map.insert("id".to_owned(), json!(format!("e{}", i + 1)));
            }
        }
    }
    let file = json!({ "format": SAVE_FORMAT, "version": SAVE_VERSION, "track": body });
    // Pretty output keeps saves readable and diff-friendly.
    serde_json::to_string_pretty(&file).unwrap_or_default()
}

/// An error as the text the UI shows.
fn describe(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Reads a track file's text, refusing files too large to be tracks before reading them.
///
/// # Errors
/// The reason the file cannot be read, for the UI.
pub fn read_file(path: &Path) -> Result<String, String> {
    let size = std::fs::metadata(path).map_err(describe)?.len();
    if size > MAX_FILE_BYTES as u64 {
        return Err(format!("file is larger than {MAX_FILE_BYTES} bytes"));
    }
    std::fs::read_to_string(path).map_err(describe)
}

/// Writes save text to a file.
///
/// # Errors
/// The reason the file cannot be written, for the UI.
pub fn write_file(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(describe)
}

#[cfg(test)]
mod tests;
