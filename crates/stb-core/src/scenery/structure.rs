//! A simple placed structure (T-047): a blocky stand-in for a grandstand, building,
//! gantry or wall with a world position, a rotation and a size. Unlike a tree band it
//! is not tied to the road, so it stays where it was put when the layout changes.
//! Field names are camelCase, as the other `.stbtrack` fields (`structures` in a save).
//!
//! The detailed art comes later from the Blender polish stage, which reads the
//! [`StructureKind`] tag; here a structure is only plain boxes ([`structure_beams`]).

mod parts;

use std::fmt;

use serde::{Deserialize, Serialize};

pub use super::structure_kind::{DefaultSize, StructureKind};
use crate::ground::MAX_COORDINATE_M;
pub use parts::{
    GANTRY_BEAM_M, GANTRY_POST_M, GRANDSTAND_TIERS, STRUCTURE_MESH_PREFIX, structure_beams,
    structure_mesh_names,
};

/// Most structures one track may have, which bounds memory and export time.
pub const MAX_STRUCTURES: usize = 256;
/// Prefix of structure ids (`s1`, `s2`, ...).
pub const STRUCTURE_ID_PREFIX: &str = "s";
/// Smallest width, depth or height a structure may have, metres.
pub const MIN_STRUCTURE_SIZE_M: f64 = 0.5;
/// Largest width or depth a structure may have, metres.
pub const MAX_STRUCTURE_FOOTPRINT_M: f64 = 300.0;
/// Tallest a structure may be, metres.
pub const MAX_STRUCTURE_HEIGHT_M: f64 = 100.0;
/// Whether a new structure is solid to cars.
pub const DEFAULT_COLLIDES: bool = true;
/// How far a structure's base is sunk into the ground, metres, so it never floats on a slope.
pub const STRUCTURE_SINK_M: f64 = 0.3;

/// A structure's saved description.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Structure {
    /// Unique id within the document (`s1`, `s2`, ...).
    pub id: String,
    /// What it stands in for.
    pub kind: StructureKind,
    /// World X of its centre (east), metres.
    pub x: f64,
    /// World Z of its centre (south; the plan's north is `-z`), metres.
    pub z: f64,
    /// Turn of its front about the vertical, degrees, clockwise on the map; 0 puts the
    /// width along east-west.
    pub rotation_deg: f64,
    /// Length along its front, metres.
    pub width_m: f64,
    /// Depth front to back, metres.
    pub depth_m: f64,
    /// Height, metres.
    pub height_m: f64,
    /// Whether a car collides with it. On unless the user turns it off; a file saved
    /// before the switch existed reads as on.
    #[serde(default = "default_collides")]
    pub collides: bool,
}

/// The saved default of [`Structure::collides`].
const fn default_collides() -> bool {
    DEFAULT_COLLIDES
}

/// Why a structure is not valid.
#[derive(Debug, Clone, PartialEq)]
pub enum StructureError {
    /// A number is not finite or is out of its range; holds the field's words.
    OutOfRange(&'static str),
}

impl fmt::Display for StructureError {
    /// The words the editor shows.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange(what) => write!(f, "the structure's {what} is out of range"),
        }
    }
}

impl std::error::Error for StructureError {}

impl Structure {
    /// A structure of `kind` at world (`x`, `z`) with the kind's default size, facing
    /// along the map's east-west axis.
    #[must_use]
    pub fn new(id: &str, kind: StructureKind, x: f64, z: f64) -> Self {
        let size = kind.default_size();
        Self {
            id: id.to_owned(),
            kind,
            x,
            z,
            rotation_deg: 0.0,
            width_m: size.width_m,
            depth_m: size.depth_m,
            height_m: size.height_m,
            collides: DEFAULT_COLLIDES,
        }
    }

    /// Whether every number is in range.
    ///
    /// # Errors
    /// [`StructureError::OutOfRange`] naming the first number that is not.
    pub fn check(&self) -> Result<(), StructureError> {
        let within = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        let size = |v: f64, hi: f64| within(v, MIN_STRUCTURE_SIZE_M, hi);
        let checks = [
            (
                "x position",
                within(self.x, -MAX_COORDINATE_M, MAX_COORDINATE_M),
            ),
            (
                "z position",
                within(self.z, -MAX_COORDINATE_M, MAX_COORDINATE_M),
            ),
            ("rotation", within(self.rotation_deg, 0.0, 360.0)),
            ("width", size(self.width_m, MAX_STRUCTURE_FOOTPRINT_M)),
            ("depth", size(self.depth_m, MAX_STRUCTURE_FOOTPRINT_M)),
            ("height", size(self.height_m, MAX_STRUCTURE_HEIGHT_M)),
        ];
        match checks.into_iter().find(|(_, ok)| !ok) {
            Some((what, _)) => Err(StructureError::OutOfRange(what)),
            None => Ok(()),
        }
    }

    /// The footprint's four corners in world (x, z), going round from the front-left.
    #[must_use]
    pub fn footprint(&self) -> [(f64, f64); 4] {
        let (hw, hd) = (self.width_m / 2.0, self.depth_m / 2.0);
        [(-hw, -hd), (hw, -hd), (hw, hd), (-hw, hd)].map(|(u, v)| self.to_world(u, v))
    }

    /// The world (x, z) of the point `u` along the front and `v` back from the middle.
    #[must_use]
    pub fn to_world(&self, u: f64, v: f64) -> (f64, f64) {
        let (sin, cos) = self.rotation_deg.to_radians().sin_cos();
        (self.x + u * cos - v * sin, self.z + u * sin + v * cos)
    }

    /// The height its base stands at: the lowest ground under its centre and corners,
    /// less [`STRUCTURE_SINK_M`]. `None` when no ground lies under any of them.
    #[must_use]
    pub fn base_height(&self, ground: &dyn Fn(f64, f64) -> Option<f64>) -> Option<f64> {
        let mut spots = vec![(self.x, self.z)];
        spots.extend(self.footprint());
        let lowest = spots
            .into_iter()
            .filter_map(|(x, z)| ground(x, z))
            .min_by(f64::total_cmp)?;
        Some(lowest - STRUCTURE_SINK_M)
    }
}

#[cfg(test)]
mod tests;
