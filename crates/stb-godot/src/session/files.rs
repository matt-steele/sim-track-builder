//! Files for the session: opening and saving `.stbtrack` files (TRK-9, TRK-19),
//! the built-in presets, and exporting the layout as an Assetto Corsa track folder.

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use stb_core::editor::{PRESET_COUNT, open_file, open_preset};
use stb_core::export::{ExportSpec, build_track_files_with_ai, prepare_line, verify, write_files};
use stb_core::layout::{FileError, MAX_FILE_BYTES};
use stb_core::line::ai_centreline;

use super::{Session, describe_error};

/// Seconds in a day.
const DAY_S: u64 = 86_400;

/// Civil `(year, month, day)` for a count of days since 1970-01-01
/// (Howard Hinnant's `civil_from_days`, valid for every date after 1970).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// A Unix time as an ISO 8601 UTC timestamp, as the web app writes `createdAt`.
#[must_use]
pub fn iso_utc(unix_s: u64) -> String {
    let (year, month, day) = civil_from_days(unix_s / DAY_S);
    let rest = unix_s % DAY_S;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.000Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

/// The current time as an ISO 8601 UTC timestamp.
fn now_iso() -> String {
    iso_utc(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs()),
    )
}

impl Session {
    /// Opens a `.stbtrack` file in place of the current layout (undoable).
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn open_path(&mut self, path: &Path) -> Result<(), String> {
        // Check the size before reading, so a huge file is refused rather than loaded.
        let size = fs::metadata(path).map_err(describe_error)?.len();
        if size > MAX_FILE_BYTES as u64 {
            return Err(FileError::TooLarge.to_string());
        }
        let text = fs::read_to_string(path).map_err(describe_error)?;
        let doc = open_file(&text).map_err(describe_error)?;
        let now = self.now();
        self.editor.open(doc, now).map_err(describe_error)
    }

    /// Saves the layout as a `.stbtrack` file; `name` replaces the file's name when not empty.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn save_path(&self, path: &Path, name: &str) -> Result<(), String> {
        let text = self.editor.document().to_file_text(name, &now_iso());
        fs::write(path, text).map_err(describe_error)
    }

    /// The names of the built-in presets, in menu order.
    #[must_use]
    pub fn preset_names() -> Vec<String> {
        (0..PRESET_COUNT)
            .filter_map(|i| open_preset(i)?.ok())
            .map(|doc| doc.meta().name.clone())
            .collect()
    }

    /// Opens built-in preset `index` in place of the current layout (undoable).
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn load_preset(&mut self, index: usize) -> Result<(), String> {
        let doc = open_preset(index)
            .ok_or_else(|| format!("there is no preset {}", index.saturating_add(1)))?;
        let now = self.now();
        self.editor
            .open(doc.map_err(describe_error)?, now)
            .map_err(describe_error)
    }

    /// Builds, checks and writes the closed layout to `<out_dir>/<id>/`; returns that folder.
    /// The start line goes on the straightest stretch, the grass is fitted to the turns, and
    /// `ai/fast_lane.ai` follows the racing line.
    ///
    /// # Errors
    /// The reason, as text for the UI (for example, the loop is not closed yet).
    pub fn export(&self, out_dir: &Path, id: &str) -> Result<String, String> {
        if out_dir.as_os_str().is_empty() {
            return Err("choose a folder to export into".to_owned());
        }
        let line = self.editor.layout().centreline().map_err(describe_error)?;
        let mut spec = ExportSpec::new(id);
        if !self.name().trim().is_empty() {
            self.name().trim().clone_into(&mut spec.display_name);
        }
        let (line, spec) = prepare_line(&line, &spec).map_err(describe_error)?;
        // The AI drives the racing line, starting where the road's start line now is.
        let start = line.frames()[0].position;
        let ai_line = ai_centreline(self.editor.layout(), self.editor.racing_line(), start)
            .map_err(describe_error)?;
        let files = build_track_files_with_ai(&line, &ai_line, &spec).map_err(describe_error)?;
        verify(&files).map_err(describe_error)?;
        let folder = write_files(out_dir, &files).map_err(describe_error)?;
        Ok(folder.display().to_string())
    }
}

#[cfg(test)]
mod tests;
