//! A track folder on disk, read lazily: the file list up front, and each parsed
//! file once, the first time a check asks for it.
//!
//! Parsed files are cached for the life of the [`TrackFolder`] so the `.kn5`
//! (Mugello's is 369 MB) is read and parsed once however many checks use it.
//! The raw bytes are dropped as soon as they are parsed; drop the folder to
//! free the parsed data.

mod listing;
mod load;

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use serde_json::Value;
use stb_core::acdata::AiPoint;
use stb_core::kn5::Kn5;

use crate::ini::Ini;
pub use load::LoadError;

/// The model list.
pub const MODELS_INI: &str = "models.ini";
/// Surface definitions.
pub const SURFACES_INI: &str = "data/surfaces.ini";
/// Map placement for `map.png`.
pub const MAP_INI: &str = "data/map.ini";
/// The AI racing line.
pub const FAST_LANE: &str = "ai/fast_lane.ai";
/// The AI pit lane line.
pub const PIT_LANE: &str = "ai/pit_lane.ai";
/// The line the hotlap challenge (Time Attack) times against, version 3.
pub const IDEAL_LINE: &str = "data/ideal_line.ai";
/// The hotlap challenge's (Time Attack's) checkpoints.
pub const OVERLAYS_INI: &str = "data/overlays.ini";
/// Track picker details.
pub const UI_JSON: &str = "ui/ui_track.json";
/// The in-game map image.
pub const MAP_PNG: &str = "map.png";
/// Track picker outline image.
pub const OUTLINE_PNG: &str = "ui/outline.png";
/// Track picker preview image.
pub const PREVIEW_PNG: &str = "ui/preview.png";
/// Extension of model files.
pub const KN5_EXTENSION: &str = ".kn5";
/// Extension of DDS textures.
pub const DDS_EXTENSION: &str = ".dds";
/// Extension of ini files.
pub const INI_EXTENSION: &str = ".ini";
/// `models.ini` section key naming a model file.
pub const MODEL_FILE_KEY: &str = "FILE";

/// One parsed `.kn5` listed by the track.
#[derive(Debug)]
pub struct ModelKn5 {
    /// The file, relative to the folder, as found on disk.
    pub file: String,
    /// The parsed model, or why it could not be read.
    pub kn5: Result<Kn5, LoadError>,
}

/// The `.kn5` files a track loads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Models {
    /// Model files as written in `models.ini` (or the `<id>.kn5` fallback).
    pub files: Vec<String>,
    /// Whether they came from `models.ini`; false when AC's `<id>.kn5` fallback applies.
    pub listed: bool,
}

/// An exported track folder, such as `content/tracks/my_oval/`.
#[derive(Debug)]
pub struct TrackFolder {
    /// The folder on disk.
    root: PathBuf,
    /// The folder name, which AC uses as the track id.
    id: String,
    /// Every regular file, relative with `/` separators.
    files: BTreeSet<String>,
    /// Cached `models.ini` reading.
    models: OnceCell<Result<Models, LoadError>>,
    /// Cached parsed models.
    kn5s: OnceCell<Vec<ModelKn5>>,
    /// Cached `data/surfaces.ini`.
    surfaces: OnceCell<Result<Ini, LoadError>>,
    /// Cached `ui/ui_track.json`.
    ui: OnceCell<Result<Value, LoadError>>,
    /// Cached `ai/fast_lane.ai` points.
    fast_lane: OnceCell<Result<Vec<AiPoint>, LoadError>>,
    /// Cached `ai/pit_lane.ai` points.
    pit_lane: OnceCell<Result<Vec<AiPoint>, LoadError>>,
}

impl TrackFolder {
    /// Opens `root` and lists its files. Nothing is parsed yet.
    ///
    /// # Errors
    /// A [`LoadError`] if `root` is not a readable folder or holds too many files.
    pub fn open(root: &Path) -> Result<Self, LoadError> {
        // The folder name is the track id, as AC sees it.
        let id = root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .ok_or_else(|| LoadError::Io(format!("{} is not a folder", root.display())))?;
        let files = listing::list_files(root)?;
        Ok(Self {
            root: root.to_path_buf(),
            id,
            files,
            models: OnceCell::new(),
            kn5s: OnceCell::new(),
            surfaces: OnceCell::new(),
            ui: OnceCell::new(),
            fast_lane: OnceCell::new(),
            pit_lane: OnceCell::new(),
        })
    }

    /// The folder on disk.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The track id: the folder name.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Every regular file, relative with `/` separators, sorted.
    pub fn files(&self) -> impl Iterator<Item = &str> {
        self.files.iter().map(String::as_str)
    }

    /// Whether `path` (relative, `/` separators) exists with exactly this case.
    #[must_use]
    pub fn has(&self, path: &str) -> bool {
        self.files.contains(path)
    }

    /// The file on disk matching `path` ignoring case, as Windows would find it.
    #[must_use]
    pub fn find_ignoring_case(&self, path: &str) -> Option<&str> {
        self.files().find(|f| f.eq_ignore_ascii_case(path))
    }

    /// Reads a file's bytes, refusing missing and oversized files.
    ///
    /// # Errors
    /// [`LoadError::Missing`], [`LoadError::TooLarge`] or [`LoadError::Io`].
    pub fn read(&self, path: &str) -> Result<Vec<u8>, LoadError> {
        if !self.has(path) {
            return Err(LoadError::Missing);
        }
        load::read_capped(&self.root.join(path))
    }

    /// Reads and parses an `.ini` file (not cached; ini files are small).
    ///
    /// # Errors
    /// The read error, or [`LoadError::Parse`] describing the bad line.
    pub fn ini(&self, path: &str) -> Result<Ini, LoadError> {
        load::parse_ini_bytes(&self.read(path)?)
    }

    /// The model files the track loads: `models.ini`, or `<id>.kn5` when it is missing.
    pub fn models(&self) -> &Result<Models, LoadError> {
        self.models.get_or_init(|| load::models(self))
    }

    /// Every listed model, parsed. A model whose file is missing gets [`LoadError::Missing`].
    pub fn kn5s(&self) -> &[ModelKn5] {
        self.kn5s.get_or_init(|| load::kn5s(self))
    }

    /// `data/surfaces.ini`, parsed.
    pub fn surfaces(&self) -> &Result<Ini, LoadError> {
        self.surfaces.get_or_init(|| self.ini(SURFACES_INI))
    }

    /// `ui/ui_track.json`, parsed.
    pub fn ui(&self) -> &Result<Value, LoadError> {
        self.ui.get_or_init(|| load::json(&self.read(UI_JSON)?))
    }

    /// `ai/fast_lane.ai` points.
    pub fn fast_lane(&self) -> &Result<Vec<AiPoint>, LoadError> {
        self.fast_lane
            .get_or_init(|| load::ai_line(self, FAST_LANE))
    }

    /// `ai/pit_lane.ai` points ([`LoadError::Missing`] when the track has none).
    pub fn pit_lane(&self) -> &Result<Vec<AiPoint>, LoadError> {
        self.pit_lane.get_or_init(|| load::ai_line(self, PIT_LANE))
    }
}

#[cfg(test)]
mod tests;
