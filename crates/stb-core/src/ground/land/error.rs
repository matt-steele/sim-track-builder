//! Why the land could not be built.

use std::fmt;

use spade::InsertionError;

use super::MAX_LAND_NODES;

/// Why the land could not be built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LandError {
    /// A spacing, margin, shoulder or blend is not a usable number.
    BadSpec,
    /// There is nothing for the land to meet.
    NoSeams,
    /// The land would need more than [`MAX_LAND_NODES`] grid nodes.
    TooLarge,
    /// Two seams cross where the triangulation cannot split them (T-239).
    SeamsCross,
    /// A vertex could not be triangulated (not finite, or far too large).
    Triangulation(InsertionError),
}

impl fmt::Display for LandError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::BadSpec => write!(f, "the land's spacing, margin and blend must be positive"),
            Self::NoSeams => write!(f, "the land has no road to meet"),
            Self::TooLarge => write!(f, "the land would need more than {MAX_LAND_NODES} points"),
            Self::SeamsCross => write!(
                f,
                "road or area edges cross where the land cannot join them"
            ),
            Self::Triangulation(e) => write!(f, "the land could not be triangulated ({e:?})"),
        }
    }
}

impl std::error::Error for LandError {}
