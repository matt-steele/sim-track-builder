//! Why a scene could not be built, with a one-line message for each case.

use std::fmt;

use super::markers::MAX_SLOTS;
use crate::grid::GridError;
use crate::mesh::RibbonError;
use crate::naming::NameError;
use crate::timing::TimingError;
use crate::track::CentrelineError;

/// Why a scene could not be built.
#[derive(Debug, Clone, PartialEq)]
pub enum SceneError {
    /// A ground mesh could not be built.
    Mesh(RibbonError),
    /// A slot count is 0 or above 24; holds which one.
    BadSlots(&'static str),
    /// A width or tile size is not a positive finite number; holds which one.
    BadSize(&'static str),
    /// A texture name is empty, has odd characters, or repeats; holds which.
    BadName(&'static str),
    /// The track name breaks AC's track id rule (T-069).
    BadTrackId(NameError),
    /// The road bends within the stretch the grid and pit boxes need; holds that
    /// stretch's length, metres.
    NotStraight(f64),
    /// The chosen start/finish straight is too short for the grid and pit boxes; holds
    /// the length they need, metres (T-073).
    StartTooShort(f64),
    /// Moving the start line produced an invalid loop.
    Line(CentrelineError),
    /// The grass band is wider than the tightest turn leaves room for.
    GrassTooWide,
    /// The grid or pit box shape is out of its limits (T-023).
    BadGrid(GridError),
    /// The sector lines cannot be timed (T-024).
    Timing(TimingError),
    /// A point-to-point road is too short for its grid, pits, timed stretch and run-out;
    /// holds the length needed, metres (T-071).
    OpenTooShort(f64),
    /// The road is open but the scene has no start and finish for it, or the other way
    /// round (T-071).
    OpenMismatch,
}

impl fmt::Display for SceneError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One message per case.
        match self {
            Self::Mesh(e) => write!(f, "{e}"),
            Self::BadSlots(what) => write!(f, "{what} must be between 1 and {MAX_SLOTS}"),
            Self::BadSize(what) => write!(f, "{what} must be a positive number"),
            Self::BadTrackId(e) => write!(f, "{e}"),
            Self::BadName(what) => write!(
                f,
                "{what} must be unique, non-empty letters, digits, - _ or ."
            ),
            Self::BadGrid(e) => write!(f, "{e}"),
            Self::GrassTooWide => {
                write!(f, "the grass band is wider than the tightest turn allows")
            }
            Self::Line(e) => write!(f, "{e}"),
            Self::Timing(e) => write!(f, "sector lines: {e}"),
            Self::OpenTooShort(needed_m) => write!(
                f,
                "a point-to-point road needs at least {needed_m:.0} m for the grid, the pit boxes and the run-out past the finish; lengthen it or move the start line"
            ),
            Self::OpenMismatch => write!(
                f,
                "a point-to-point road needs a start and a finish, and a circuit has neither"
            ),
            Self::StartTooShort(needed_m) => write!(
                f,
                "the start/finish straight must be at least {needed_m:.0} m long for the grid and pit boxes"
            ),
            Self::NotStraight(needed_m) => write!(
                f,
                "the grid and pit boxes need a straight (or one with gentle kinks) at least {needed_m:.0} m long; lengthen one straight to that"
            ),
        }
    }
}

impl std::error::Error for SceneError {}

#[cfg(test)]
mod tests;
