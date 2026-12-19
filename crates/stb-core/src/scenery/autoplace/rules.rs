//! The placement rules: every spacing, offset and threshold Auto-place uses, in one place
//! (no hard-coded values elsewhere). Defaults follow the Blender stage's former
//! `placement.json`, which in turn followed docs/reference/TRACKSIDE.md.

use crate::scenery::{DecorCategory, StructureKind};

/// One thing Auto-place makes: a rule and the kind of item it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rule {
    /// The gantry over the start line.
    Gantry,
    /// Braking boards counting down before slow corners.
    BrakingBoard,
    /// Marshal posts round the lap.
    MarshalPost,
    /// Cones beside each marshal post.
    Cone,
    /// Grandstand modules on the main straight.
    Grandstand,
    /// Tyre runs at the entry of fast corners.
    Tecpro,
    /// Hoardings round the outside of corners.
    Hoarding,
    /// Light poles along the main straight.
    LightPole,
}

impl Rule {
    /// Every rule, in the order they are placed (boards first: drivers brake by them).
    pub const ALL: [Self; 8] = [
        Self::Gantry,
        Self::BrakingBoard,
        Self::MarshalPost,
        Self::Cone,
        Self::Grandstand,
        Self::Tecpro,
        Self::Hoarding,
        Self::LightPole,
    ];

    /// The kind of item the rule stands.
    #[must_use]
    pub fn kind(self) -> StructureKind {
        match self {
            Self::Gantry => StructureKind::Gantry,
            Self::BrakingBoard => StructureKind::BrakingBoard,
            Self::MarshalPost => StructureKind::MarshalPost,
            Self::Cone => StructureKind::Cone,
            Self::Grandstand => StructureKind::Grandstand,
            Self::Tecpro => StructureKind::TyreStack,
            Self::Hoarding => StructureKind::Hoarding,
            Self::LightPole => StructureKind::LightPole,
        }
    }

    /// The Decor category the rule belongs to, which Auto-place is run for.
    #[must_use]
    pub fn category(self) -> DecorCategory {
        self.kind().category()
    }

    /// The name used in reports of what was skipped.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Gantry => "start gantry",
            Self::BrakingBoard => "braking boards",
            Self::MarshalPost => "marshal posts",
            Self::Cone => "cones",
            Self::Grandstand => "grandstands",
            Self::Tecpro => "tyre runs",
            Self::Hoarding => "hoardings",
            Self::LightPole => "light poles",
        }
    }
}

/// The start gantry: how far its legs stand outside the road and the widest span allowed.
#[derive(Debug, Clone, PartialEq)]
pub struct GantryRules {
    /// Gap from each road edge to its leg, metres.
    pub leg_gap_m: f64,
    /// Widest the gantry may be, metres.
    pub max_width_m: f64,
}

/// Braking boards: a countdown before each corner drivers brake for.
#[derive(Debug, Clone, PartialEq)]
pub struct BoardRules {
    /// Distances before the turn-in, metres.
    pub distances_m: Vec<f64>,
    /// Least turn that gets boards, degrees.
    pub min_turn_deg: f64,
    /// Spare straight needed beyond the longest board, metres.
    pub margin_m: f64,
    /// Largest mean radius that gets boards, metres.
    pub max_radius_m: f64,
    /// Fewest boards a straight must hold (a countdown is never one lone board).
    pub min_boards: usize,
    /// Corners of at most this radius add a short board, metres.
    pub hairpin_radius_m: f64,
    /// Distance of that short board, metres.
    pub hairpin_distance_m: f64,
    /// Gap from the road edge, metres (boards stand nearer than other items).
    pub edge_gap_m: f64,
}

/// Marshal posts round the lap.
#[derive(Debug, Clone, PartialEq)]
pub struct MarshalRules {
    /// Distance between posts, metres.
    pub spacing_m: f64,
    /// How far ahead a corner decides which side a post stands on, metres.
    pub corner_look_m: f64,
}

/// Cones beside each marshal post.
#[derive(Debug, Clone, PartialEq)]
pub struct ConeRules {
    /// Cones per post.
    pub per_post: usize,
    /// Distance between a cone and the post, metres.
    pub offset_m: f64,
}

/// Grandstand modules opposite the pit lane.
#[derive(Debug, Clone, PartialEq)]
pub struct GrandstandRules {
    /// Modules.
    pub count: usize,
    /// Gap between modules, metres.
    pub gap_m: f64,
    /// Width of one module, metres.
    pub width_m: f64,
}

/// Tyre runs at the entry of fast corners.
#[derive(Debug, Clone, PartialEq)]
pub struct TecproRules {
    /// Least turn, degrees.
    pub min_turn_deg: f64,
    /// Least straight before the corner, metres.
    pub min_approach_m: f64,
}

/// Hoardings round the outside of corners.
#[derive(Debug, Clone, PartialEq)]
pub struct HoardingRules {
    /// Least turn, degrees.
    pub min_turn_deg: f64,
    /// Hoardings per corner.
    pub count: usize,
    /// Distance between them, metres.
    pub spacing_m: f64,
    /// Width of one, metres.
    pub width_m: f64,
}

/// Light poles on the main straight.
#[derive(Debug, Clone, PartialEq)]
pub struct PoleRules {
    /// Distance between poles, metres.
    pub spacing_m: f64,
}

/// Every rule and the fitting limits.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementRules {
    /// Least gap between items, metres.
    pub clearance_m: f64,
    /// Least gap from the road edge, metres.
    pub edge_gap_m: f64,
    /// Step out from the edge when searching for a spot, metres.
    pub search_step_m: f64,
    /// Furthest out from the edge to search, metres.
    pub search_max_m: f64,
    /// Spacing of the points a footprint is checked at, metres.
    pub sample_m: f64,
    /// A corner turning less than this is a kink, not a corner, degrees.
    pub kink_deg: f64,
    /// How far a seed may move a spacing's phase, as a share of the spacing (0 with seed 0).
    pub jitter_share: f64,
    /// The start gantry.
    pub gantry: GantryRules,
    /// Braking boards.
    pub board: BoardRules,
    /// Marshal posts.
    pub marshal: MarshalRules,
    /// Cones.
    pub cone: ConeRules,
    /// Grandstands.
    pub grandstand: GrandstandRules,
    /// Tyre runs.
    pub tecpro: TecproRules,
    /// Hoardings.
    pub hoarding: HoardingRules,
    /// Light poles.
    pub pole: PoleRules,
}

impl Default for PlacementRules {
    /// The repository's rules, the same as the Blender stage used.
    fn default() -> Self {
        Self {
            clearance_m: 1.0,
            edge_gap_m: 3.0,
            search_step_m: 0.5,
            search_max_m: 45.0,
            sample_m: 1.0,
            kink_deg: 15.0,
            jitter_share: 0.3,
            gantry: GantryRules {
                leg_gap_m: 1.5,
                max_width_m: 60.0,
            },
            board: BoardRules {
                distances_m: vec![300.0, 200.0, 100.0],
                min_turn_deg: 45.0,
                margin_m: 30.0,
                max_radius_m: 160.0,
                min_boards: 2,
                hairpin_radius_m: 60.0,
                hairpin_distance_m: 50.0,
                edge_gap_m: 1.5,
            },
            marshal: MarshalRules {
                spacing_m: 250.0,
                corner_look_m: 300.0,
            },
            cone: ConeRules {
                per_post: 2,
                offset_m: 3.6,
            },
            grandstand: GrandstandRules {
                count: 4,
                gap_m: 2.0,
                width_m: 15.0,
            },
            tecpro: TecproRules {
                min_turn_deg: 60.0,
                min_approach_m: 150.0,
            },
            hoarding: HoardingRules {
                min_turn_deg: 30.0,
                count: 3,
                spacing_m: 7.0,
                width_m: 5.5,
            },
            pole: PoleRules { spacing_m: 90.0 },
        }
    }
}

#[cfg(test)]
mod tests;
