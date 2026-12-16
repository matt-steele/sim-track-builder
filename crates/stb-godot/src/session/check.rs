//! Validates a written track folder (T-194), so an export AC or Formula Libre would
//! refuse is reported as failed instead of "Exported".
//!
//! The same `stb-validate` checks that run in CI re-read the folder with our own
//! parsers. Only errors fail an export; warnings (a known Time Attack suspect, say)
//! do not.

use std::path::Path;

use stb_validate::{Severity, TrackFolder, Validator};

/// Most errors named in the failure text; the rest are counted.
pub const MAX_LISTED_ERRORS: usize = 3;

/// Why the folder at `folder` fails validation, as UI text, or `None` when it has no
/// errors. A folder that cannot be read back at all counts as a failure.
#[must_use]
pub fn validation_failure(folder: &Path) -> Option<String> {
    // Re-read the folder as the validator would, then run every built-in check.
    let track = match TrackFolder::open(folder) {
        Ok(track) => track,
        Err(e) => {
            return Some(format!(
                "The track was written but cannot be read back: {e}"
            ));
        }
    };
    let report = Validator::builtin().run(&track);
    // The errors only, as the findings' own one-line texts.
    let errors: Vec<String> = report
        .findings()
        .filter(|f| f.severity == Severity::Error)
        .map(|f| f.message.clone())
        .collect();
    if errors.is_empty() {
        return None;
    }
    // Name the first few and count the rest, so the message stays a few lines.
    let listed = errors[..errors.len().min(MAX_LISTED_ERRORS)].join("; ");
    let more = errors.len().saturating_sub(MAX_LISTED_ERRORS);
    let tail = if more > 0 {
        format!(" (and {more} more)")
    } else {
        String::new()
    };
    Some(format!(
        "The track was written to {} but fails validation, so the sim may refuse it: {listed}{tail}",
        folder.display()
    ))
}

#[cfg(test)]
mod tests;
