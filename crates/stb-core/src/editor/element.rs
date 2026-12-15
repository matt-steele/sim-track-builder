//! New elements with friendly defaults, and element kinds by name (TRK-1).

use std::fmt;

use crate::layout::{
    ApexType, CornerSpec, DEFAULT_TIGHTNESS, ElementSpec, StraightSpec, TurnDirection,
};

/// Width of the first elements of a new layout, metres (as the web app).
pub const DEFAULT_WIDTH_M: f64 = 8.0;
/// A new corner turns this many degrees.
const NEW_CORNER_TURN_DEG: f64 = 120.0;

/// The two kinds of element. A chicane is a corner, a corner and (if needed) a straight
/// between; there is no kind of its own (U-37).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ElementKind {
    /// A straight.
    Straight,
    /// A corner.
    Corner,
}

impl ElementKind {
    /// Every kind, in the order the editor lists them.
    pub const ALL: [Self; 2] = [Self::Straight, Self::Corner];

    /// The name used in saves and by the UI: `straight` or `corner`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Straight => "straight",
            Self::Corner => "corner",
        }
    }

    /// The kind with that name, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }
}

impl fmt::Display for ElementKind {
    /// Writes the kind's name.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The kind of an element.
#[must_use]
pub fn kind_of(element: &ElementSpec) -> ElementKind {
    match element {
        ElementSpec::Straight(_) => ElementKind::Straight,
        ElementSpec::Corner(_) => ElementKind::Corner,
    }
}

/// A new element of `kind` and width, with its length left to the defaults (TRK-3).
/// Corners start as a medium 120° right-hander.
#[must_use]
pub fn new_element(kind: ElementKind, width_m: f64) -> ElementSpec {
    match kind {
        ElementKind::Straight => ElementSpec::Straight(StraightSpec {
            width_m,
            length_m: None,
        }),
        ElementKind::Corner => ElementSpec::Corner(CornerSpec {
            width_m,
            direction: TurnDirection::Right,
            tightness: DEFAULT_TIGHTNESS,
            turn_deg: NEW_CORNER_TURN_DEG,
            radius_change: 0.0,
            width_change: 0.0,
            apex_type: ApexType::Single,
        }),
    }
}

#[cfg(test)]
mod tests;
