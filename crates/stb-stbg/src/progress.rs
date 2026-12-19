//! The progress file the editor polls while a headless build runs (TP-143): one line per
//! event, `<KIND> <text>`, the last line saying how the build ended. Same lines as the kn5
//! package's `stb_plus.panel.progress_file`, so the editor reads both with one reader.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Line kind: a step is about to run; the text is `<number>/<total> <label>`.
pub const STEP: &str = "STEP";
/// Line kind: the build passed its checks; the text is the report's file name.
pub const DONE: &str = "DONE";
/// Line kind: the build stopped; the text is why, on one line.
pub const FAILED: &str = "FAILED";

/// Appends progress lines to a file.
#[derive(Debug)]
pub struct ProgressFile {
    path: PathBuf,
}

impl ProgressFile {
    /// Starts a fresh, empty file at `path`, replacing one from an earlier run.
    ///
    /// # Errors
    /// When the folder or file cannot be created.
    pub fn create(path: &Path) -> io::Result<Self> {
        // Make the folder, then truncate the file so a stale run cannot be mistaken for this one.
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, "")?;
        Ok(Self {
            path: path.to_path_buf(),
        })
    }

    /// Says that step `number` of `total` (counted from 1) is starting.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn step(&self, number: usize, total: usize, label: &str) -> io::Result<()> {
        self.write(STEP, &format!("{number}/{total} {label}"))
    }

    /// Says the build passed; `report` names the report file.
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn done(&self, report: &str) -> io::Result<()> {
        self.write(DONE, report)
    }

    /// Says the build stopped because of `reason` (whitespace is folded to single spaces).
    ///
    /// # Errors
    /// When the file cannot be written.
    pub fn failed(&self, reason: &str) -> io::Result<()> {
        self.write(
            FAILED,
            &reason.split_whitespace().collect::<Vec<_>>().join(" "),
        )
    }

    /// Appends one line and closes the file, so a reader sees it at once.
    fn write(&self, kind: &str, text: &str) -> io::Result<()> {
        let mut file = OpenOptions::new().append(true).open(&self.path)?;
        writeln!(file, "{kind} {text}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_written_in_order_and_failures_fold_to_one_line() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("nested/progress.txt");
        let progress = ProgressFile::create(&path).expect("creates");
        progress.step(1, 3, "Pack").expect("writes");
        progress.failed("bad\nthing  here").expect("writes");
        progress.done("report.json").expect("writes");
        let text = fs::read_to_string(&path).expect("reads");
        assert_eq!(
            text,
            "STEP 1/3 Pack\nFAILED bad thing here\nDONE report.json\n"
        );
        // A new run starts empty again.
        ProgressFile::create(&path).expect("recreates");
        assert_eq!(fs::read_to_string(&path).expect("reads"), "");
    }
}
