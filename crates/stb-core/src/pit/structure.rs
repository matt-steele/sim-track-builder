//! The solid parts of a pit road's bridge (T-220, T-189): the deck slab under it, the
//! parapets along its edges, the abutments at each end of the deck and the piers under
//! the raised road. Each part is a [`Beam`], a run of rectangular cross-sections
//! joined into a closed box, so the same description draws in the 3D preview and
//! exports as meshes. [`bridge_beams`] makes them from the built lane.

mod build;
mod mesh;
mod road;
mod tunnel;

pub use build::{StructureLane, bridge_beams, span_beams};
pub use mesh::{BEAM_TILE_M, beam_meshes};
pub use road::road_beams;
pub use tunnel::{MIN_HEADROOM_M, tunnel_beams, tunnel_spec};

use crate::math::Vec3;

/// What a beam is, which decides how it is exported: parapets, abutments and piers
/// are collision walls, the slab is only drawn. A tunnel's walls collide and its roof, which no car reaches, is only drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The deck slab under the road.
    Slab,
    /// A parapet along an edge of the road.
    Parapet,
    /// An abutment at an end of the deck.
    Abutment,
    /// A pier under the raised road.
    Pier,
    /// The roof slab of a tunnel under the bridge deck (T-192).
    Roof,
    /// A wall along a side of a tunnel (T-192).
    TunnelWall,
}

impl Part {
    /// Whether a car collides with this part (the export names it a wall).
    #[must_use]
    pub const fn collides(self) -> bool {
        !matches!(self, Self::Slab | Self::Roof)
    }
}

/// A rectangular cross-section: left-top, right-top, right-bottom, left-bottom,
/// seen looking along the beam, in world space.
pub type Section = [Vec3; 4];

/// A run of cross-sections, drawn as a closed box with a face along each side.
#[derive(Debug, Clone, PartialEq)]
pub struct Beam {
    /// What it is.
    pub part: Part,
    /// Its cross-sections in order, at least two.
    pub sections: Vec<Section>,
}

/// All the beams of a pit road's bridges.
pub type PitStructure = Vec<Beam>;

#[cfg(test)]
mod tests;
