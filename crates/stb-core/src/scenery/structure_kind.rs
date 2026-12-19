//! The kinds of decor the editor can place (T-047, T-267): blocky stand-ins for things
//! the Blender polish stage later replaces with detailed art, grouped in categories
//! ([`DecorCategory`]). The kind's saved name is the tag that stage reads to choose what
//! to build in its place.

use serde::{Deserialize, Serialize};

/// The groups the Decor card lists kinds under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DecorCategory {
    /// Grandstands, buildings, gantries and walls.
    Structures,
    /// Braking boards, hoardings and banners, which carry editable text.
    Signs,
    /// Marshal posts, cones and tyre stacks.
    Marshals,
    /// Light poles.
    Lighting,
    /// The person's own meshes, loaded from files (T-275, T-276).
    Custom,
}

impl DecorCategory {
    /// Every category, in the order the card lists them.
    pub const ALL: [Self; 5] = [
        Self::Structures,
        Self::Signs,
        Self::Marshals,
        Self::Lighting,
        Self::Custom,
    ];

    /// The name it is saved and passed around as.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Structures => "structures",
            Self::Signs => "signs",
            Self::Marshals => "marshals",
            Self::Lighting => "lighting",
            Self::Custom => "custom",
        }
    }

    /// The words the editor shows for it.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Structures => "Structures",
            Self::Signs => "Signs and boards",
            Self::Marshals => "Marshals and safety",
            Self::Lighting => "Lighting",
            Self::Custom => "Custom (FBX)",
        }
    }

    /// The kinds in this category, in listing order.
    #[must_use]
    pub fn kinds(self) -> Vec<StructureKind> {
        StructureKind::ALL
            .into_iter()
            .filter(|k| k.category() == self)
            .collect()
    }
}

/// What a placed item stands in for.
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
    /// A distance board on a post, such as the 100 m board before a corner.
    BrakingBoard,
    /// An advertising hoarding: one wide, thin panel.
    Hoarding,
    /// A banner hung high, such as one over the start line.
    Banner,
    /// A marshal post: a small box.
    MarshalPost,
    /// A traffic cone.
    Cone,
    /// A stack of tyres, as a barrier in front of a wall.
    TyreStack,
    /// A light pole: a thin post with an arm.
    LightPole,
    /// A mesh the person loaded; the item's `asset` says which (T-276).
    Custom,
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
    pub const ALL: [Self; 12] = [
        Self::Grandstand,
        Self::Building,
        Self::Gantry,
        Self::Wall,
        Self::BrakingBoard,
        Self::Hoarding,
        Self::Banner,
        Self::MarshalPost,
        Self::Cone,
        Self::TyreStack,
        Self::LightPole,
        Self::Custom,
    ];

    /// The category the card lists it under.
    #[must_use]
    pub fn category(self) -> DecorCategory {
        match self {
            Self::Grandstand | Self::Building | Self::Gantry | Self::Wall => {
                DecorCategory::Structures
            }
            Self::BrakingBoard | Self::Hoarding | Self::Banner => DecorCategory::Signs,
            Self::MarshalPost | Self::Cone | Self::TyreStack => DecorCategory::Marshals,
            Self::LightPole => DecorCategory::Lighting,
            Self::Custom => DecorCategory::Custom,
        }
    }

    /// Whether it carries a face with text on it (see `SignFace`).
    #[must_use]
    pub fn has_face(self) -> bool {
        self.category() == DecorCategory::Signs
    }

    /// Whether its face can show a picture of the person's own (T-277): the wide signs.
    #[must_use]
    pub fn shows_image(self) -> bool {
        matches!(self, Self::Hoarding | Self::Banner)
    }

    /// The name it saves as, and the tag the Blender stage reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Grandstand => "grandstand",
            Self::Building => "building",
            Self::Gantry => "gantry",
            Self::Wall => "wall",
            Self::BrakingBoard => "brakingBoard",
            Self::Hoarding => "hoarding",
            Self::Banner => "banner",
            Self::MarshalPost => "marshalPost",
            Self::Cone => "cone",
            Self::TyreStack => "tyreStack",
            Self::LightPole => "lightPole",
            Self::Custom => "custom",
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
            Self::BrakingBoard => "Braking board",
            Self::Hoarding => "Hoarding",
            Self::Banner => "Banner",
            Self::MarshalPost => "Marshal post",
            Self::Cone => "Cone",
            Self::TyreStack => "Tyre stack",
            Self::LightPole => "Light pole",
            Self::Custom => "Custom mesh",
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
            Self::BrakingBoard => (1.5, 0.15, 2.0),
            Self::Hoarding => (12.0, 0.3, 3.0),
            Self::Banner => (12.0, 0.2, 6.0),
            Self::MarshalPost => (2.5, 2.5, 2.8),
            Self::Cone => (0.4, 0.4, 0.7),
            Self::TyreStack => (4.0, 1.0, 1.2),
            Self::LightPole => (1.5, 0.4, 12.0),
            // Replaced by the mesh's own size when it is placed.
            Self::Custom => (2.0, 2.0, 2.0),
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
