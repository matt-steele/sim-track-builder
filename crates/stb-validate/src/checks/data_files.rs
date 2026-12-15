//! Every `.ini` parses, `ui/ui_track.json` parses and has the fields AC reads,
//! `data/map.ini` places the map with usable numbers, and camera sets are consistent.

mod cameras;

use serde_json::Value;

use crate::check::{Check, Finding};
use crate::track::{INI_EXTENSION, MAP_INI, TrackFolder, UI_JSON};

/// The `map.ini` section AC reads.
pub const MAP_SECTION: &str = "PARAMETERS";
/// `map.ini` values that must be positive numbers.
const MAP_POSITIVE: [&str; 3] = ["WIDTH", "HEIGHT", "SCALE_FACTOR"];
/// `map.ini` values that must be numbers.
const MAP_NUMBERS: [&str; 2] = ["X_OFFSET", "Z_OFFSET"];
/// `ui_track.json` field naming the track.
const UI_NAME: &str = "name";
/// `ui_track.json` field AC uses for the number of pit boxes (and server slots).
pub const UI_PITBOXES: &str = "pitboxes";
/// `ui_track.json` field holding the lap length, metres.
pub const UI_LENGTH: &str = "length";
/// `ui_track.json` numeric fields that should be present; Mugello writes them as strings.
const UI_NUMBERS: [&str; 2] = [UI_LENGTH, "width"];

/// Checks the text data files parse and carry what AC reads.
pub struct DataFiles;

impl Check for DataFiles {
    fn id(&self) -> &'static str {
        "data-files"
    }

    fn description(&self) -> &'static str {
        "every .ini and ui_track.json parses, with the fields AC reads"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Every ini anywhere in the folder, then the two files with required fields.
        let mut out = Vec::new();
        for path in track
            .files()
            .filter(|f| f.to_ascii_lowercase().ends_with(INI_EXTENSION))
        {
            if let Err(e) = track.ini(path) {
                out.push(Finding::error(path, e.to_string()));
            }
        }
        ui_json(track, &mut out);
        map_ini(track, &mut out);
        cameras::check_cameras(track, &mut out);
        out
    }
}

/// A JSON number, or a string holding one (as Mugello writes them).
#[must_use]
pub fn json_number(value: &Value) -> Option<f64> {
    match value {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// Checks `ui/ui_track.json`: an object with a name, a pit box count, a length and a width.
fn ui_json(track: &TrackFolder, out: &mut Vec<Finding>) {
    // A missing file is the structure check's to report.
    let ui = match track.ui() {
        Ok(ui) => ui,
        Err(crate::track::LoadError::Missing) => return,
        Err(e) => return out.push(Finding::error(UI_JSON, e.to_string())),
    };
    let Some(object) = ui.as_object() else {
        return out.push(Finding::error(UI_JSON, "is not a JSON object"));
    };
    if object
        .get(UI_NAME)
        .and_then(Value::as_str)
        .is_none_or(|n| n.trim().is_empty())
    {
        out.push(Finding::error(
            UI_JSON,
            format!("needs a non-empty \"{UI_NAME}\""),
        ));
    }
    let pitboxes = object.get(UI_PITBOXES).and_then(json_number);
    if !pitboxes.is_some_and(|n| n >= 1.0 && n.fract() == 0.0) {
        out.push(Finding::error(
            UI_JSON,
            format!("\"{UI_PITBOXES}\" must be a whole number of at least 1"),
        ));
    }
    for key in UI_NUMBERS {
        if !object
            .get(key)
            .and_then(json_number)
            .is_some_and(|n| n > 0.0)
        {
            out.push(Finding::warning(
                UI_JSON,
                format!("\"{key}\" should be a positive number"),
            ));
        }
    }
}

/// Checks `data/map.ini` has a `[PARAMETERS]` section with usable numbers.
fn map_ini(track: &TrackFolder, out: &mut Vec<Finding>) {
    // Parse errors are reported with the other ini files above.
    let Ok(ini) = track.ini(MAP_INI) else {
        return;
    };
    let Some(section) = ini.section(MAP_SECTION) else {
        return out.push(Finding::error(
            MAP_INI,
            format!("has no [{MAP_SECTION}] section"),
        ));
    };
    for key in MAP_POSITIVE {
        if !section
            .number(key)
            .is_some_and(|v| v.is_finite() && v > 0.0)
        {
            out.push(Finding::error(
                MAP_INI,
                format!("{key} must be a positive number"),
            ));
        }
    }
    for key in MAP_NUMBERS {
        if !section.number(key).is_some_and(f64::is_finite) {
            out.push(Finding::error(MAP_INI, format!("{key} must be a number")));
        }
    }
}

#[cfg(test)]
mod tests;
