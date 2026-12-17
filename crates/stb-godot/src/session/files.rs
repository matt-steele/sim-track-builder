//! Files for the session: opening and saving `.stbtrack` files (TRK-9, TRK-19),
//! the built-in presets, and exporting the layout as an Assetto Corsa track folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use stb_core::editor::{Document, Editor, PRESET_COUNT, open_file, open_preset};
use stb_core::export::{ExportSpec, write_files};
use stb_core::layout::{FileError, MAX_FILE_BYTES};

use super::check::validation_failure;
use super::problems::with_places;
use super::{Session, describe_error};

/// Prefix of a failure while the track is being built, so the user sees which step stopped.
pub const BUILD_STEP: &str = "While building the track";
/// Prefix of a failure while the track folder is being written.
pub const WRITE_STEP: &str = "While writing the track folder";

mod blender;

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
        self.editor.open(doc, now).map_err(describe_error)?;
        // What was just read is the saved state, so there is nothing unsaved yet.
        self.mark_saved();
        Ok(())
    }

    /// Saves the layout as a `.stbtrack` file; `name` replaces the file's name when not empty.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn save_path(&mut self, path: &Path, name: &str) -> Result<(), String> {
        let text = self.editor.document().to_file_text(name, &now_iso());
        fs::write(path, text).map_err(describe_error)?;
        // The file now holds exactly this document.
        self.mark_saved();
        Ok(())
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
            .map_err(describe_error)?;
        // A preset is a fresh, untitled track: nothing to save yet.
        self.mark_saved();
        Ok(())
    }

    /// Replaces the layout with a new, default track (File > New track). Undoable, so
    /// starting a new track by mistake loses nothing.
    ///
    /// # Errors
    /// The reason, as text for the UI.
    pub fn new_track(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor
            .open(Document::default(), now)
            .map_err(describe_error)?;
        // A new track is untitled and unedited, so nothing is unsaved.
        self.mark_saved();
        Ok(())
    }

    /// Builds, checks and writes the closed layout to `<out_dir>/<id>/`; reports that
    /// folder, with a note when the grid and pits were cut down to fit. The start line
    /// goes on the straightest stretch, the grass is fitted to the turns, and
    /// `ai/fast_lane.ai` follows the racing line.
    ///
    /// # Errors
    /// The reason, as text for the UI (for example, the loop is not closed yet).
    pub fn export(&self, out_dir: &Path, id: &str) -> Result<ExportReport, String> {
        self.export_job(out_dir, id)?.run()
    }

    /// The export of the layout as it is now, to run later or on another thread
    /// (T-051). Taking it is cheap: the job holds a copy of the document, layout and
    /// racing line, not the undo history, so later edits do not change it.
    ///
    /// # Errors
    /// The reason, as text for the UI, when no folder was chosen.
    pub fn export_job(&self, out_dir: &Path, id: &str) -> Result<ExportJob, String> {
        if out_dir.as_os_str().is_empty() {
            return Err("choose a folder to export into".to_owned());
        }
        Ok(ExportJob {
            editor: self.editor.export_snapshot(),
            name: self.name().trim().to_owned(),
            out_dir: out_dir.to_path_buf(),
            id: id.to_owned(),
            kind: ExportKind::AssettoCorsa,
        })
    }

    /// The Blender Toolkit packet of the layout as it is now (T-244), to run later or on
    /// another thread like [`Session::export_job`]; it writes `<out_dir>/<id>_blender/`.
    ///
    /// # Errors
    /// The reason, as text for the UI, when no folder was chosen.
    pub fn blender_job(&self, out_dir: &Path, id: &str) -> Result<ExportJob, String> {
        Ok(ExportJob {
            kind: ExportKind::BlenderToolkit,
            ..self.export_job(out_dir, id)?
        })
    }
}

/// What an [`ExportJob`] writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    /// An Assetto Corsa track folder, which Formula Libre also loads.
    AssettoCorsa,
    /// The Blender Toolkit work packet.
    BlenderToolkit,
}

/// One export, taken from the session by [`Session::export_job`], that builds,
/// checks and writes the track folder when run.
#[derive(Debug)]
pub struct ExportJob {
    /// A snapshot of the editor at the time the job was taken.
    editor: Editor,
    /// The track's display name, trimmed; empty to keep the export's default.
    name: String,
    /// The folder the track folder goes into.
    out_dir: PathBuf,
    /// The track id, which is also the track folder's name.
    id: String,
    /// What to write.
    kind: ExportKind,
}

impl ExportJob {
    /// Builds, checks and writes the track folder, then validates what was written;
    /// see [`Session::export`].
    ///
    /// # Errors
    /// The reason, as text for the UI: a build or write failure, or the validator's
    /// errors (the folder is still written, so it can be looked at).
    pub fn run(self) -> Result<ExportReport, String> {
        // The Blender packet has its own build and no AC validation.
        if self.kind == ExportKind::BlenderToolkit {
            return self.run_blender();
        }
        let mut spec = ExportSpec::new(&self.id);
        if !self.name.is_empty() {
            spec.display_name.clone_from(&self.name);
        }
        // Say which step failed; the error itself names the feature and item when it knows them.
        let mut built = self.editor.build_export(&spec).map_err(|e| {
            // Name where on the lap the editor sees trouble (T-256).
            with_places(
                &step_failure(BUILD_STEP, &e),
                &self.editor.export_problems(),
            )
        })?;
        // Keep the track's own save in the folder, so the export can be reopened for editing.
        let save = self.editor.document().to_file_text(&self.name, &now_iso());
        built.embed_source(save);
        let folder =
            write_files(&self.out_dir, &built.files).map_err(|e| step_failure(WRITE_STEP, &e))?;
        report_for(&folder, built.marker_note())
    }
}

/// The report for the written `folder`, or its validation failure: a folder AC or
/// Formula Libre would refuse is a failed export, not a success (T-194).
fn report_for(folder: &Path, note: Option<String>) -> Result<ExportReport, String> {
    // Validate what was written, not what was built, so a writer fault shows up too.
    if let Some(failure) = validation_failure(folder) {
        return Err(failure);
    }
    Ok(ExportReport {
        folder: folder.display().to_string(),
        note,
    })
}

/// A failure as UI text: the step it happened in, then the error's own description.
fn step_failure(step: &str, error: &impl std::fmt::Display) -> String {
    format!("{step}: {}", describe_error(error))
}

/// What an export wrote, for the UI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportReport {
    /// The track folder written.
    pub folder: String,
    /// Something the user should know about the export (fewer grid slots than asked), if any.
    pub note: Option<String>,
}

#[cfg(test)]
mod tests;
