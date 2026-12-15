//! Test fixtures: track folders on disk, built from scratch or exported by the core.

use std::path::PathBuf;

use stb_core::export::{ExportSpec, build_track_files, write_files};
use stb_core::track::{CentrelineSource, OvalSpec};
use tempfile::TempDir;

use crate::check::{Check, Finding, Severity};
use crate::track::TrackFolder;

/// Texture side for exported fixtures, small so tests stay fast.
const FIXTURE_TEXTURE_SIDE: u32 = 16;

/// A track folder in a temporary directory, deleted when dropped.
pub struct Fixture {
    /// Keeps the temporary directory alive.
    _dir: TempDir,
    /// The track folder inside it.
    pub root: PathBuf,
}

impl Fixture {
    /// An empty track folder named `id`.
    pub fn empty(id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join(id);
        std::fs::create_dir(&root).unwrap();
        Self { _dir: dir, root }
    }

    /// The default oval, exported by the core into a folder named `id`.
    pub fn oval(id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let line = OvalSpec::default().centreline().unwrap();
        let mut spec = ExportSpec::new(id);
        spec.texture_side = FIXTURE_TEXTURE_SIDE;
        let files = build_track_files(&line, &spec).unwrap();
        let root = write_files(dir.path(), &files).unwrap();
        Self { _dir: dir, root }
    }

    /// Writes `bytes` to `path` (relative), creating folders.
    pub fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let full = self.root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, bytes).unwrap();
    }

    /// Reads `path` (relative).
    pub fn read(&self, path: &str) -> Vec<u8> {
        std::fs::read(self.root.join(path)).unwrap()
    }

    /// Deletes `path` (relative).
    pub fn remove(&self, path: &str) {
        std::fs::remove_file(self.root.join(path)).unwrap();
    }

    /// Opens the folder fresh, so nothing is cached from an earlier look.
    pub fn track(&self) -> TrackFolder {
        TrackFolder::open(&self.root).unwrap()
    }

    /// `check`'s findings on this folder, as `severity: file: message` lines.
    pub fn run(&self, check: &dyn Check) -> Vec<String> {
        check
            .run(&self.track())
            .iter()
            .map(Finding::to_string)
            .collect()
    }

    /// Only `check`'s errors.
    pub fn errors(&self, check: &dyn Check) -> Vec<String> {
        check
            .run(&self.track())
            .into_iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| f.to_string())
            .collect()
    }
}

/// Whether any line contains `needle`.
pub fn mentions(lines: &[String], needle: &str) -> bool {
    lines.iter().any(|l| l.contains(needle))
}
