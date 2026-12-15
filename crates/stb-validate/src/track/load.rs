//! Reading and parsing the files a [`TrackFolder`] caches.

use std::fmt;
use std::io::Read;
use std::path::Path;

use serde_json::Value;
use stb_core::acdata::{AiPoint, read_fast_lane};
use stb_core::kn5::{Kn5Error, read_kn5};

use super::{KN5_EXTENSION, MODEL_FILE_KEY, MODELS_INI, ModelKn5, Models, TrackFolder};
use crate::ini::{Ini, parse_ini};

/// Largest file read, bytes. Mugello's biggest `.kn5` is 369 MB.
pub const MAX_FILE_BYTES: u64 = 1 << 30;

/// Why a file could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The file does not exist.
    Missing,
    /// The file is larger than [`MAX_FILE_BYTES`]; holds its size.
    TooLarge(u64),
    /// The file could not be read; holds the reason.
    Io(String),
    /// The file was read but is malformed; holds the parser's message.
    Parse(String),
    /// A `.kn5` was read but does not parse; kept whole so checks can tell the causes apart.
    Kn5(Kn5Error),
}

impl fmt::Display for LoadError {
    /// A one-line description.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Missing => write!(f, "file is missing"),
            Self::TooLarge(n) => {
                write!(f, "file is {n} bytes, over the {MAX_FILE_BYTES} byte limit")
            }
            Self::Io(e) => write!(f, "cannot read: {e}"),
            Self::Parse(e) => write!(f, "{e}"),
            Self::Kn5(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Reads a whole file, refusing one over [`MAX_FILE_BYTES`].
///
/// # Errors
/// [`LoadError::TooLarge`] or [`LoadError::Io`].
pub(super) fn read_capped(path: &Path) -> Result<Vec<u8>, LoadError> {
    let io = |e: std::io::Error| LoadError::Io(e.to_string());
    let file = std::fs::File::open(path).map_err(io)?;
    let size = file.metadata().map_err(io)?.len();
    if size > MAX_FILE_BYTES {
        return Err(LoadError::TooLarge(size));
    }
    // Read through a limit too, in case the file grows while being read.
    let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(LoadError::TooLarge(bytes.len() as u64));
    }
    Ok(bytes)
}

/// Parses ini bytes, mapping the error.
///
/// # Errors
/// [`LoadError::Parse`] naming the bad line.
pub(super) fn parse_ini_bytes(bytes: &[u8]) -> Result<Ini, LoadError> {
    parse_ini(bytes).map_err(|e| LoadError::Parse(e.to_string()))
}

/// Parses JSON bytes.
///
/// # Errors
/// [`LoadError::Parse`] with serde's message (which names the line and column).
pub(super) fn json(bytes: &[u8]) -> Result<Value, LoadError> {
    serde_json::from_slice(bytes).map_err(|e| LoadError::Parse(e.to_string()))
}

/// The model list: each `FILE=` in `models.ini`, or `<id>.kn5` if there is no `models.ini`.
pub(super) fn models(track: &TrackFolder) -> Result<Models, LoadError> {
    match track.ini(MODELS_INI) {
        Ok(ini) => Ok(Models {
            files: ini
                .sections
                .iter()
                .filter_map(|s| s.get(MODEL_FILE_KEY))
                .map(str::to_owned)
                .collect(),
            listed: true,
        }),
        // AC's fallback: a track without models.ini loads the kn5 named after the folder.
        Err(LoadError::Missing) => Ok(Models {
            files: vec![format!("{}{KN5_EXTENSION}", track.id())],
            listed: false,
        }),
        Err(e) => Err(e),
    }
}

/// Reads and parses every model the track lists, one at a time so only one file's bytes are held.
pub(super) fn kn5s(track: &TrackFolder) -> Vec<ModelKn5> {
    let Ok(models) = track.models() else {
        return Vec::new();
    };
    models
        .files
        .iter()
        .map(|listed| {
            // Resolve the way Windows would, so a case slip is still parsed (structure warns about it).
            let file = track
                .find_ignoring_case(listed)
                .unwrap_or(listed)
                .to_owned();
            let kn5 = track
                .read(&file)
                .and_then(|bytes| read_kn5(&bytes).map_err(LoadError::Kn5));
            ModelKn5 { file, kn5 }
        })
        .collect()
}

/// Reads an AI line file's points.
pub(super) fn ai_line(track: &TrackFolder, path: &str) -> Result<Vec<AiPoint>, LoadError> {
    let bytes = track.read(path)?;
    read_fast_lane(&bytes).map_err(|e| LoadError::Parse(e.to_string()))
}
