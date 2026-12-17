//! The kinds of simple structure the editor can place (T-047): blocky stand-ins for
//! things the Blender polish stage later replaces with detailed art. The kind's saved
//! name is the tag that stage reads to choose what to build in its place.

use serde::{Deserialize, Serialize};

/// What a placed structure stands in for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum StructureKind {
    /// Spectator stand: three tiers that step up away from the track.
    Grandstand,
    /// A plain building: one box.
    Building,
    /// A gantry: two posts and a beam across the top.
    Gantry,
    /// A free-standing wall: one long, thin box.
    Wall,
}

/// A kind's default size when it is first placed, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DefaultSize {
    /// Length along the structure's front, metres.
    pub width_m: f64,
    /// Depth front to back, metres.
    pub depth_m: f64,
    /// Height, metres.
    pub height_m: f64,
}

impl StructureKind {
    /// Every kind, in the order the editor lists them.
    pub const ALL: [Self; 4] = [Self::Grandstand, Self::Building, Self::Gantry, Self::Wall];

    /// The name it saves as, and the tag the Blender stage reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Grandstand => "grandstand",
            Self::Building => "building",
            Self::Gantry => "gantry",
            Self::Wall => "wall",
        }
    }

    /// The words the editor shows for it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Grandstand => "Grandstand",
            Self::Building => "Building",
            Self::Gantry => "Gantry",
            Self::Wall => "Wall",
        }
    }

    /// The kind saved as `name`, if any.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// The size a new structure of this kind starts with.
    #[must_use]
    pub fn default_size(self) -> DefaultSize {
        let (width_m, depth_m, height_m) = match self {
            Self::Grandstand => (60.0, 12.0, 9.0),
            Self::Building => (20.0, 12.0, 8.0),
            Self::Gantry => (16.0, 1.5, 6.0),
            Self::Wall => (30.0, 0.6, 3.0),
        };
        DefaultSize {
            width_m,
            depth_m,
            height_m,
        }
    }
}

#[cfg(test)]
mod tests;
