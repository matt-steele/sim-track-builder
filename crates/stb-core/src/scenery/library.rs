//! The model library as the editor sees it (T-252): each model has an id, the kind it
//! stands in for, a surface it snaps to and a distance at which its detailed variant
//! gives way to its cheap one (its level of detail, LOD). The ids match the models of
//! the Blender stage's library (`stb_plus.library.models`), so a structure that names
//! one is drawn with that model there and with boxes here.

use super::StructureKind;

/// Which surface a model stands on when it is placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Snap {
    /// The lowest ground under it.
    Ground,
    /// The highest road surface under it (a bridge deck, the pit road).
    Road,
}

/// Which variant of a model is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lod {
    /// The detailed variant, seen up close.
    High,
    /// The cheap variant: one outline box, seen from far away.
    Low,
}

/// Suffix of a low-detail mesh's name (after the structure's id), as in the Blender
/// library's `_lod1` groups.
pub const LOW_LOD_TAG: &str = "lod1";
/// Distance, metres, at which a big model changes to its low variant.
pub const FAR_SWAP_M: f64 = 250.0;
/// Distance, metres, at which a small model changes to its low variant.
pub const NEAR_SWAP_M: f64 = 120.0;

/// One model of the library.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LibraryModel {
    /// The id a structure names it by.
    pub id: &'static str,
    /// What it stands in for; a structure of another kind cannot name it.
    pub kind: StructureKind,
    /// The surface a new structure of this model stands on.
    pub snap: Snap,
    /// Distance, metres, past which the low variant is drawn.
    pub swap_distance_m: f64,
}

/// Builds one catalogue row.
const fn row(id: &'static str, kind: StructureKind, snap: Snap, far_m: f64) -> LibraryModel {
    LibraryModel {
        id,
        kind,
        snap,
        swap_distance_m: far_m,
    }
}

/// Every model, in the order the editor lists them.
pub const MODELS: [LibraryModel; 10] = [
    row(
        "grandstand",
        StructureKind::Grandstand,
        Snap::Ground,
        FAR_SWAP_M,
    ),
    row(
        "start_gantry",
        StructureKind::Gantry,
        Snap::Ground,
        FAR_SWAP_M,
    ),
    row(
        "light_pole",
        StructureKind::LightPole,
        Snap::Ground,
        FAR_SWAP_M,
    ),
    row(
        "hoarding",
        StructureKind::Hoarding,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
    row(
        "marshal_post",
        StructureKind::MarshalPost,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
    row("cone", StructureKind::Cone, Snap::Road, NEAR_SWAP_M),
    row(
        "distance_board_300",
        StructureKind::BrakingBoard,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
    row(
        "distance_board_200",
        StructureKind::BrakingBoard,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
    row(
        "distance_board_100",
        StructureKind::BrakingBoard,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
    row(
        "distance_board_50",
        StructureKind::BrakingBoard,
        Snap::Ground,
        NEAR_SWAP_M,
    ),
];

/// The model with `id`, if the library has it.
#[must_use]
pub fn model(id: &str) -> Option<&'static LibraryModel> {
    MODELS.iter().find(|m| m.id == id)
}

/// The models a structure of `kind` may use, in listing order.
#[must_use]
pub fn models_of(kind: StructureKind) -> Vec<&'static LibraryModel> {
    MODELS.iter().filter(|m| m.kind == kind).collect()
}

#[cfg(test)]
mod tests;
