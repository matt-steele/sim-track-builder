//! The boxes a structure is drawn with: one to three plain boxes per kind, each a
//! [`Beam`] so the 3D preview and the export draw exactly the same thing.

mod small;

use super::{Structure, StructureKind};
use crate::math::Vec3;
use crate::pit::{Beam, Part};
use crate::scenery::library::{LOW_LOD_TAG, Lod};

/// Tiers of a grandstand: each is taller than the one in front of it.
pub const GRANDSTAND_TIERS: usize = 3;
/// Thickness of a gantry's posts, metres.
pub const GANTRY_POST_M: f64 = 0.8;
/// Height of a gantry's top beam, metres.
pub const GANTRY_BEAM_M: f64 = 1.2;
/// Prefix of a structure mesh's name: it has no leading physics number, so AC only draws it.
pub const STRUCTURE_MESH_PREFIX: &str = "STRUCT_";

/// A box in the structure's own frame: `u` along the front, `v` back from the front,
/// both from the middle, and heights from the base.
pub(super) struct LocalBox {
    /// Least and most `u`.
    pub u: (f64, f64),
    /// Least and most `v`.
    pub v: (f64, f64),
    /// Bottom and top heights.
    pub y: (f64, f64),
}

/// The boxes of `s` in its own frame.
fn local_boxes(s: &Structure) -> Vec<LocalBox> {
    let (hw, hd, h) = (s.width_m / 2.0, s.depth_m / 2.0, s.height_m);
    match s.kind {
        StructureKind::BrakingBoard
        | StructureKind::Hoarding
        | StructureKind::Banner
        | StructureKind::MarshalPost
        | StructureKind::Cone
        | StructureKind::TyreStack
        | StructureKind::LightPole => small::boxes(s),
        // A custom mesh is drawn from its own triangles; this box is only its outline.
        StructureKind::Building | StructureKind::Wall | StructureKind::Custom => vec![LocalBox {
            u: (-hw, hw),
            v: (-hd, hd),
            y: (0.0, h),
        }],
        StructureKind::Grandstand => (0..GRANDSTAND_TIERS)
            .map(|i| {
                // Each tier is one slice of the depth, and one step higher than the last.
                let slice = s.depth_m / GRANDSTAND_TIERS as f64;
                let front = -hd + slice * i as f64;
                LocalBox {
                    u: (-hw, hw),
                    v: (front, front + slice),
                    y: (0.0, h * (i + 1) as f64 / GRANDSTAND_TIERS as f64),
                }
            })
            .collect(),
        StructureKind::Gantry => {
            // Posts never take more than a quarter of the span each, nor all the height.
            let post = GANTRY_POST_M.min(s.width_m / 4.0);
            let beam = GANTRY_BEAM_M.min(h / 2.0);
            vec![
                LocalBox {
                    u: (-hw, -hw + post),
                    v: (-hd, hd),
                    y: (0.0, h),
                },
                LocalBox {
                    u: (hw - post, hw),
                    v: (-hd, hd),
                    y: (0.0, h),
                },
                LocalBox {
                    u: (-hw + post, hw - post),
                    v: (-hd, hd),
                    y: (h - beam, h),
                },
            ]
        }
    }
}

/// The box of `s` a picture is shown on: the wide sign's one box, in its own frame.
pub(super) fn panel_box(s: &Structure) -> Option<LocalBox> {
    local_boxes(s).into_iter().next()
}

/// How many meshes an item of `kind` exports as: one per box, whatever its size.
fn box_count(kind: StructureKind) -> usize {
    local_boxes(&Structure::new("", kind, 0.0, 0.0)).len()
}

/// The names of the meshes `s` exports as, in the order [`structure_beams`] gives its
/// boxes: `STRUCT_<kind>_<id>_<n>`. The kind is the tag the Blender stage reads.
#[must_use]
pub fn structure_mesh_names(s: &Structure) -> Vec<String> {
    structure_mesh_names_lod(s, Lod::High)
}

/// The names of the meshes of `s`'s `lod` variant: the high one as
/// [`structure_mesh_names`], the low one `STRUCT_<kind>_<id>_lod1_1`.
#[must_use]
pub fn structure_mesh_names_lod(s: &Structure, lod: Lod) -> Vec<String> {
    let stem = format!("{STRUCTURE_MESH_PREFIX}{}_{}", s.kind.name(), s.id);
    match lod {
        Lod::High => (1..=box_count(s.kind))
            .map(|n| format!("{stem}_{n}"))
            .collect(),
        Lod::Low => vec![format!("{stem}_{LOW_LOD_TAG}_1")],
    }
}

/// `s` as boxes in world space with its base at height `base_m`. Each is a two-section
/// [`Beam`] running back through the structure, drawn only (no collision).
#[must_use]
pub fn structure_beams(s: &Structure, base_m: f64) -> Vec<Beam> {
    structure_beams_lod(s, base_m, Lod::High)
}

/// The boxes of `s`'s `lod` variant: the high one is [`structure_beams`], the low one a
/// single box round the whole footprint and height.
#[must_use]
pub fn structure_beams_lod(s: &Structure, base_m: f64, lod: Lod) -> Vec<Beam> {
    let point = |u: f64, v: f64, y: f64| {
        let (x, z) = s.to_world(u, v);
        Vec3::new(x, base_m + y, z)
    };
    let (hw, hd) = (s.width_m / 2.0, s.depth_m / 2.0);
    let boxes = match lod {
        Lod::High => local_boxes(s),
        Lod::Low => vec![LocalBox {
            u: (-hw, hw),
            v: (-hd, hd),
            y: (0.0, s.height_m),
        }],
    };
    boxes
        .iter()
        .map(|b| {
            // A section across the width at depth `v`: left-top, right-top, right-bottom, left-bottom.
            let section = |v: f64| {
                [
                    point(b.u.0, v, b.y.1),
                    point(b.u.1, v, b.y.1),
                    point(b.u.1, v, b.y.0),
                    point(b.u.0, v, b.y.0),
                ]
            };
            Beam {
                part: Part::Slab,
                sections: vec![section(b.v.0), section(b.v.1)],
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
