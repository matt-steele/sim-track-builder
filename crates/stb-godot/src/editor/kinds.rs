//! New elements with friendly defaults, and type changes that remember an
//! element's other settings (TRK-1). A port of the web app's `element-factory`.

use stb_core::layout::{
    ApexType, ChicaneDirection, ChicaneSpec, CornerSpec, DEFAULT_RESTRICTION, DEFAULT_TIGHTNESS,
    ElementSpec, StraightSpec, TurnDirection,
};

/// Degrees of turn a new corner starts with.
pub const NEW_CORNER_TURN_DEG: f64 = 120.0;

/// The three element types, numbered as the UI's type picker lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementKind {
    /// A straight.
    Straight,
    /// A corner.
    Corner,
    /// A chicane.
    Chicane,
}

impl ElementKind {
    /// Every kind, in the UI's order.
    pub const ALL: [Self; 3] = [Self::Straight, Self::Corner, Self::Chicane];

    /// The kind at a UI index (0 straight, 1 corner, 2 chicane).
    ///
    /// # Errors
    /// A message for any other index.
    pub fn from_index(index: i64) -> Result<Self, String> {
        usize::try_from(index)
            .ok()
            .and_then(|i| Self::ALL.get(i).copied())
            .ok_or_else(|| format!("unknown element type {index}"))
    }

    /// The kind's UI index.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// The kind of an element.
    #[must_use]
    pub fn of(element: &ElementSpec) -> Self {
        match element {
            ElementSpec::Straight(_) => Self::Straight,
            ElementSpec::Corner(_) => Self::Corner,
            ElementSpec::Chicane(_) => Self::Chicane,
        }
    }

    /// A new element of this kind and width, its length left automatic (TRK-3).
    /// Corners start as a medium 120° right-hander, chicanes as a medium left-right.
    #[must_use]
    pub fn create(self, width_m: f64) -> ElementSpec {
        match self {
            Self::Straight => ElementSpec::Straight(StraightSpec {
                width_m,
                length_m: None,
            }),
            Self::Corner => ElementSpec::Corner(CornerSpec {
                width_m,
                direction: TurnDirection::Right,
                tightness: DEFAULT_TIGHTNESS,
                turn_deg: NEW_CORNER_TURN_DEG,
                radius_change: 0.0,
                width_change: 0.0,
                apex_type: ApexType::Single,
            }),
            Self::Chicane => ElementSpec::Chicane(ChicaneSpec {
                width_m,
                length_m: None,
                direction: ChicaneDirection::LeftRight,
                restriction: DEFAULT_RESTRICTION,
            }),
        }
    }
}

/// The last settings an element had as each type, so changing back restores them.
pub type KindMemory = [Option<ElementSpec>; 3];

/// Sets an element's width, whatever its type.
pub fn set_width(element: &mut ElementSpec, width_m: f64) {
    match element {
        ElementSpec::Straight(s) => s.width_m = width_m,
        ElementSpec::Corner(c) => c.width_m = width_m,
        ElementSpec::Chicane(c) => c.width_m = width_m,
    }
}

/// Changes `element` to `kind`. Its old settings go into `memory`; the new type
/// comes back from memory, else from defaults. The width is kept either way, so
/// the track around it still joins up.
pub fn switch_kind(element: &mut ElementSpec, kind: ElementKind, memory: &mut KindMemory) {
    let width = element.width_m();
    let mut next = memory[kind.index()]
        .take()
        .unwrap_or_else(|| kind.create(width));
    set_width(&mut next, width);
    let old = std::mem::replace(element, next);
    let slot = ElementKind::of(&old).index();
    memory[slot] = Some(old);
}

#[cfg(test)]
mod tests;
