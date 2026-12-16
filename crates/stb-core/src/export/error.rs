//! The error type for exporting a track folder.

use std::fmt;

use crate::acdata::{AiError, DataError};
use crate::ground::{AreaError, GroundError, LandError};
use crate::kerb::KerbError;
use crate::kn5::Kn5Error;
use crate::layout::LayoutError;
use crate::pit::PitExportError;
use crate::scene::SceneError;
use crate::surface::CurveError;
use crate::texture::{ImageError, PngError};
use crate::track::CentrelineError;
use crate::wall::WallError;

/// Why a track folder could not be built, checked or written.
#[derive(Debug)]
pub enum ExportError {
    /// The layout's centreline could not be built.
    Layout(LayoutError),
    /// The AI line could not be laid out along the racing line.
    Centreline(CentrelineError),
    /// The scene could not be built.
    Scene(SceneError),
    /// The `.kn5` could not be written or read back.
    Kn5(Kn5Error),
    /// A text data file could not be written.
    Data(DataError),
    /// The AI line could not be written or read back.
    Ai(AiError),
    /// An image could not be made.
    Image(ImageError),
    /// A PNG could not be encoded.
    Png(PngError),
    /// The pit lane cannot be exported.
    Pit(PitExportError),
    /// The elevation points could not be made into a road surface.
    Surface(CurveError),
    /// An off-track area cannot be built; holds its name and why.
    Area(String, AreaError),
    /// The off-track areas could not be triangulated.
    Ground(GroundError),
    /// The land round the track could not be built.
    Land(LandError),
    /// A wall does not fit the layout; holds its id and why (T-022).
    Wall(String, WallError),
    /// A kerb could not be placed on the track (T-020).
    Kerb(KerbError),
    /// A setting is out of range; holds which one.
    BadSetting(&'static str),
    /// A point-to-point track has something its export does not support yet; holds
    /// what (T-071).
    PointToPoint(&'static str),
    /// A written file failed its check; holds what was wrong.
    Verify(String),
    /// A file or folder could not be written.
    Io(std::io::Error),
}

impl fmt::Display for ExportError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Wrapped errors are shown with a short prefix saying which stage failed.
        match self {
            Self::Layout(e) => write!(f, "layout: {e}"),
            Self::Centreline(e) => write!(f, "racing line: {e}"),
            Self::Scene(e) => write!(f, "scene: {e}"),
            Self::Kn5(e) => write!(f, "kn5: {e}"),
            Self::Data(e) => write!(f, "data file: {e}"),
            Self::Ai(e) => write!(f, "AI line: {e}"),
            Self::Image(e) => write!(f, "image: {e}"),
            Self::Png(e) => write!(f, "png: {e}"),
            Self::Pit(e) => write!(f, "{e}"),
            Self::Surface(e) => write!(f, "elevation: {e}"),
            Self::Area(name, e) => write!(f, "area \"{name}\": {e}"),
            Self::Ground(e) => write!(f, "areas: {e}"),
            Self::Land(e) => write!(f, "land: {e}"),
            Self::Wall(id, e) => write!(f, "wall {id}: {e}"),
            Self::Kerb(e) => write!(f, "kerbs: {e}"),
            Self::BadSetting(what) => write!(f, "{what} is out of range"),
            Self::PointToPoint(what) => write!(f, "point-to-point tracks: {what}"),
            Self::Verify(what) => write!(f, "check failed: {what}"),
            Self::Io(e) => write!(f, "writing files: {e}"),
        }
    }
}

impl std::error::Error for ExportError {}

/// Lets `?` convert each stage's error.
macro_rules! from_error {
    ($($source:ty => $variant:ident),* $(,)?) => {
        $(impl From<$source> for ExportError {
            /// Wraps the stage's error.
            fn from(e: $source) -> Self {
                Self::$variant(e)
            }
        })*
    };
}

from_error! {
    LayoutError => Layout,
    CentrelineError => Centreline,
    SceneError => Scene,
    Kn5Error => Kn5,
    DataError => Data,
    AiError => Ai,
    ImageError => Image,
    PngError => Png,
    PitExportError => Pit,
    CurveError => Surface,
    GroundError => Ground,
    LandError => Land,
    KerbError => Kerb,
    std::io::Error => Io,
}

#[cfg(test)]
mod tests;
