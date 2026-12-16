//! Why an edit was refused: one error type for every document edit.

use std::fmt;

use super::document::MIN_ELEMENTS;
use crate::layout::{LayoutError, MAX_ELEMENTS};
use crate::pit::PitError;

/// Why an edit was refused.
#[derive(Debug, Clone, PartialEq)]
pub enum EditError {
    /// No element at that index.
    NoSuchElement(usize),
    /// Removing would leave fewer than [`MIN_ELEMENTS`].
    TooFewElements,
    /// Adding would pass [`MAX_ELEMENTS`].
    TooManyElements,
    /// A field name or value the element does not accept; holds the reason.
    BadField(String),
    /// The edited layout cannot be built.
    Layout(LayoutError),
    /// The edited pit lane is not valid (T-039).
    Pit(PitError),
}

impl fmt::Display for EditError {
    /// A one-line description for the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchElement(i) => write!(f, "there is no element {}", i.saturating_add(1)),
            Self::TooFewElements => write!(f, "a track needs at least {MIN_ELEMENTS} elements"),
            Self::TooManyElements => write!(f, "a track can have at most {MAX_ELEMENTS} elements"),
            Self::BadField(why) => write!(f, "{why}"),
            Self::Layout(e) => write!(f, "{e}"),
            Self::Pit(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for EditError {}
