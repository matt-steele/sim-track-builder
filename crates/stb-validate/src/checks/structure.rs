//! The folder holds the files the Mugello reference has that AC needs, and
//! `models.ini` lists `.kn5` files that exist.

use crate::check::{Check, Finding, Severity};
use crate::ini::Section;
use crate::track::{
    FAST_LANE, KN5_EXTENSION, MAP_INI, MAP_PNG, MODEL_FILE_KEY, MODELS_INI, OUTLINE_PNG,
    PREVIEW_PNG, SURFACES_INI, TrackFolder, UI_JSON,
};

/// Files every track needs, from the Mugello reference; a missing one is an error.
pub const REQUIRED: [&str; 3] = [SURFACES_INI, FAST_LANE, UI_JSON];
/// Files Mugello has that AC can run without; a missing one is a warning.
pub const RECOMMENDED: [&str; 4] = [MAP_PNG, MAP_INI, OUTLINE_PNG, PREVIEW_PNG];
/// `models.ini` keys that hold an `x,y,z` triple.
const TRIPLE_KEYS: [&str; 2] = ["POSITION", "ROTATION"];
/// Values in a triple.
const TRIPLE_LEN: usize = 3;
/// Longest track folder name AC accepts (the AC track guide).
pub const MAX_ID_LEN: usize = 32;

/// Checks the folder layout against the Mugello reference.
pub struct Structure;

impl Check for Structure {
    fn id(&self) -> &'static str {
        "structure"
    }

    fn description(&self) -> &'static str {
        "folder layout matches the Mugello reference and models.ini lists existing .kn5 files"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Reference files first, then the model list and its entries.
        let mut out = Vec::new();
        track_id(track.id(), &mut out);
        for path in REQUIRED {
            presence(track, path, true, &mut out);
        }
        for path in RECOMMENDED {
            presence(track, path, false, &mut out);
        }
        models(track, &mut out);
        if let Ok(ini) = track.ini(MODELS_INI) {
            for section in &ini.sections {
                model_section(section, &mut out);
            }
        }
        unlisted_models(track, &mut out);
        out
    }
}

/// Warns when the folder name breaks the AC track guide's rule: at most [`MAX_ID_LEN`]
/// characters, all lowercase letters, digits or underscores.
fn track_id(id: &str, out: &mut Vec<Finding>) {
    let allowed = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_';
    if id.len() > MAX_ID_LEN || !id.bytes().all(allowed) {
        out.push(Finding::new(
            Severity::Warning,
            None,
            format!("folder name {id} should be at most {MAX_ID_LEN} characters of a-z, 0-9 and _"),
        ));
    }
}

/// Reports `path` if missing (an error when `required`) or present only with different case.
fn presence(track: &TrackFolder, path: &str, required: bool, out: &mut Vec<Finding>) {
    if track.has(path) {
        return;
    }
    if let Some(found) = track.find_ignoring_case(path) {
        // Windows finds it; case-sensitive systems (and some loaders) will not.
        out.push(Finding::warning(
            path,
            format!("found only as {found}; names are case sensitive outside Windows"),
        ));
    } else if required {
        out.push(Finding::error(path, "missing"));
    } else {
        out.push(Finding::warning(
            path,
            "missing (the Mugello reference has it)",
        ));
    }
}

/// Checks the model list: present, not empty, and every file on disk.
fn models(track: &TrackFolder, out: &mut Vec<Finding>) {
    let models = match track.models() {
        Ok(models) => models,
        Err(e) => return out.push(Finding::error(MODELS_INI, e.to_string())),
    };
    if !models.listed {
        out.push(Finding::warning(
            MODELS_INI,
            format!("missing; AC falls back to {}{KN5_EXTENSION}", track.id()),
        ));
    } else if models.files.is_empty() {
        out.push(Finding::error(MODELS_INI, "lists no FILE entries"));
    }
    for file in &models.files {
        presence(track, file, true, out);
    }
}

/// Checks one `[MODEL_n]` section has a `FILE` and well-formed `POSITION` and `ROTATION`.
fn model_section(section: &Section, out: &mut Vec<Finding>) {
    let name = &section.name;
    if section.get(MODEL_FILE_KEY).is_none_or(str::is_empty) {
        out.push(Finding::error(
            MODELS_INI,
            format!("[{name}] has no {MODEL_FILE_KEY}"),
        ));
    }
    for key in TRIPLE_KEYS {
        match section.get(key) {
            None => out.push(Finding::warning(
                MODELS_INI,
                format!("[{name}] has no {key}"),
            )),
            Some(value) if !is_triple(value) => out.push(Finding::error(
                MODELS_INI,
                format!("[{name}] {key}={value} is not three numbers"),
            )),
            Some(_) => {}
        }
    }
}

/// Whether `value` is `x,y,z` with three finite numbers.
fn is_triple(value: &str) -> bool {
    let parts: Vec<_> = value.split(',').map(|p| p.trim().parse::<f64>()).collect();
    parts.len() == TRIPLE_LEN
        && parts
            .iter()
            .all(|p| p.as_ref().is_ok_and(|v| v.is_finite()))
}

/// Warns about top-level `.kn5` files AC will not load because nothing lists them.
fn unlisted_models(track: &TrackFolder, out: &mut Vec<Finding>) {
    let Ok(models) = track.models() else {
        return;
    };
    for file in track
        .files()
        .filter(|f| !f.contains('/') && f.to_ascii_lowercase().ends_with(KN5_EXTENSION))
    {
        if !models.files.iter().any(|m| m.eq_ignore_ascii_case(file)) {
            out.push(Finding::warning(
                file,
                format!("not listed in {MODELS_INI}, so AC will not load it"),
            ));
        }
    }
}

#[cfg(test)]
mod tests;
