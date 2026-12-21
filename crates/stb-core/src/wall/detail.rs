//! Real geometry for the wall kinds that are more than a box (T-291): the metal
//! barrier's three ribbed rails on posts, the tyre wall's stacks behind bolted
//! urethane sheet, and the diffusion layers' separate red standoff blocks.
//!
//! The editor builds these shapes, the 3D preview draws them, the export writes them
//! to the `.kn5` and carries their mesh names in the contract; the Blender stage only
//! polishes them. A part with no detail here (concrete, catch fence, crash block) stays
//! the box [`wall_meshes`](super::wall_meshes) makes. The collision box of a detailed
//! part is still that box, hidden, so cars hit a smooth face and not a thousand tyres.

mod blocks;
mod builder;
mod frame;
mod rails;
mod shapes;
mod tyres;

use super::look::WallLook;
use super::path::WallSection;
use crate::kn5::Mesh;
use crate::math::Vec3;

/// Whether `look` is drawn with detail geometry rather than a box.
#[must_use]
pub fn has_detail(look: WallLook) -> bool {
    matches!(
        look,
        WallLook::Armco | WallLook::TyreWall | WallLook::Standoff | WallLook::Crash
    )
}

/// The detail meshes of a wall part drawn as `look` over `sections`, `height_m` tall on
/// the ground `ground` gives, with material `material`, each under `limit` vertices.
/// `None` when `look` has no detail (see [`has_detail`]); fewer than two sections give
/// an empty list.
#[must_use]
pub fn detail_meshes(
    look: WallLook,
    sections: &[WallSection],
    height_m: f64,
    ground: &dyn Fn(Vec3) -> f64,
    material: i32,
    limit: usize,
) -> Option<Vec<Mesh>> {
    if !has_detail(look) {
        return None;
    }
    if sections.len() < 2 {
        return Some(Vec::new());
    }
    let frames = frame::frames(sections, height_m, ground);
    let pieces = match look {
        WallLook::Armco => rails::pieces(&frames, height_m),
        WallLook::TyreWall => tyres::pieces(&frames, height_m, ground),
        WallLook::Crash => blocks::slab(&frames),
        _ => blocks::pieces(&frames),
    };
    Some(builder::pack(pieces, material, limit))
}

#[cfg(test)]
mod tests;
