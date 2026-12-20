//! A simple placed structure (T-047): a blocky stand-in for a grandstand, building,
//! gantry or wall with a world position, a rotation and a size. Unlike a tree band it
//! is not tied to the road, so it stays where it was put when the layout changes.
//! Field names are camelCase, as the other `.stbtrack` fields (`structures` in a save).
//!
//! The detailed art comes later from the Blender polish stage, which reads the
//! [`StructureKind`] tag; here a structure is only plain boxes ([`structure_beams`]).

mod face;
mod panel;
mod parts;

use std::fmt;

use serde::{Deserialize, Serialize};

use super::library;
pub use super::structure_kind::{DecorCategory, DefaultSize, StructureKind};
use crate::ground::MAX_COORDINATE_M;
pub use face::{
    DEFAULT_BANNER_TEXT, DEFAULT_BOARD_TEXT, DEFAULT_INK, DEFAULT_PAPER, DecorOrigin, SignFace,
    is_colour,
};
pub use panel::sign_panel;
pub use parts::{
    GANTRY_BEAM_M, GANTRY_POST_M, GRANDSTAND_TIERS, STRUCTURE_MESH_PREFIX, structure_beams,
    structure_beams_lod, structure_mesh_names, structure_mesh_names_lod,
};

/// Most structures one track may have, which bounds memory and export time.
pub const MAX_STRUCTURES: usize = 256;
/// Prefix of structure ids (`s1`, `s2`, ...).
pub const STRUCTURE_ID_PREFIX: &str = "s";
/// Smallest width, depth or height a structure may have, metres.
pub const MIN_STRUCTURE_SIZE_M: f64 = 0.1;
/// Largest width or depth a structure may have, metres.
pub const MAX_STRUCTURE_FOOTPRINT_M: f64 = 300.0;
/// Tallest a structure may be, metres.
pub const MAX_STRUCTURE_HEIGHT_M: f64 = 100.0;
/// Whether a new structure is solid to cars.
pub const DEFAULT_COLLIDES: bool = true;
/// Whether a new structure stands on the road surface instead of the lowest ground.
pub const DEFAULT_ON_ROAD: bool = false;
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
    /// Whether it stands on the highest road surface under it (a bridge deck, the pit
    /// road, the road itself) rather than on the lowest ground. Off unless the user
    /// turns it on; a file saved before the switch existed reads as off.
    #[serde(default)]
    pub on_road: bool,
    /// Who put it here (T-267); an edit by hand makes it [`DecorOrigin::Hand`].
    #[serde(default, skip_serializing_if = "DecorOrigin::is_default")]
    pub origin: DecorOrigin,
    /// Whether Auto-place must leave it alone even if it made it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub locked: bool,
    /// What a sign says and its colours; `None` for items with no face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<SignFace>,
    /// The id of the loaded mesh a [`StructureKind::Custom`] item draws; `None` for
    /// every other kind (T-276).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// The id of the library model it is drawn with (T-252), which must suit its kind;
    /// `None` draws the kind's plain boxes. A file saved before models existed reads as
    /// `None`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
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
    /// A sign's face cannot be drawn; holds the reason.
    BadFace(&'static str),
    /// The mesh a custom item draws is missing, or a plain item names one.
    BadAsset(&'static str),
    /// The library model is unknown or is not one for the structure's kind.
    BadModel(&'static str),
}

impl fmt::Display for StructureError {
    /// The words the editor shows.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange(what) => write!(f, "the structure's {what} is out of range"),
            Self::BadFace(why) | Self::BadAsset(why) | Self::BadModel(why) => f.write_str(why),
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
            on_road: DEFAULT_ON_ROAD,
            origin: DecorOrigin::Hand,
            locked: false,
            face: SignFace::default_for(kind),
            asset: None,
            model: None,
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
        if let Some((what, _)) = checks.into_iter().find(|(_, ok)| !ok) {
            return Err(StructureError::OutOfRange(what));
        }
        // A custom item names its mesh and no other kind does.
        if (self.kind == StructureKind::Custom)
            != self.asset.as_ref().is_some_and(|a| !a.is_empty())
        {
            return Err(StructureError::BadAsset(
                "only a custom item has a mesh, and it must have one",
            ));
        }
        // A model must be one of the library's and suit the kind.
        if let Some(id) = &self.model {
            if library::model(id).is_none_or(|m| m.kind != self.kind) {
                return Err(StructureError::BadModel(
                    "the model does not suit this kind",
                ));
            }
        }
        // A face must be drawable, and only a kind with a face may hold one.
        match &self.face {
            Some(_) if !self.kind.has_face() => {
                Err(StructureError::BadFace("only a sign has a face"))
            }
            // Only the wide signs can show a picture; a board is lettering only.
            Some(face) if face.image.is_some() && !self.kind.shows_image() => Err(
                StructureError::BadFace("only a hoarding or banner can show a picture"),
            ),
            Some(face) => face.check().map_err(StructureError::BadFace),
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

    /// The height its base stands at, less [`STRUCTURE_SINK_M`]. `layers` lists the
    /// heights of every surface under a spot, lowest first. A structure on the ground
    /// takes the lowest surface under its centre and corners; one on the road takes the
    /// highest surface at each spot (the deck over a road, not the road under it) and
    /// the lowest of those, so it never floats. `None` when nothing lies under any spot.
    #[must_use]
    pub fn base_height(&self, layers: &dyn Fn(f64, f64) -> Vec<f64>) -> Option<f64> {
        // Step 1: the surface each spot stands on.
        let mut spots = vec![(self.x, self.z)];
        spots.extend(self.footprint());
        let stands = spots.into_iter().filter_map(|(x, z)| {
            let heights = layers(x, z);
            if self.on_road {
                heights.last().copied()
            } else {
                heights.first().copied()
            }
        });
        // Step 2: the lowest of them, sunk a little.
        Some(stands.min_by(f64::total_cmp)? - STRUCTURE_SINK_M)
    }
}

#[cfg(test)]
mod tests;
