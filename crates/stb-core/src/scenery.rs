//! Scenery round the track (T-043): trees, and simple placed structures (T-047), decor later (see the scenery
//! proposal in the project files).
//!
//! The user edits rules, not trees. A [`TreeBand`] is anchored to the road like a
//! wall: a stretch, a side, a gap from the road edge and a depth, with a density, a
//! spacing, a species mix and a seed. [`scatter_band`] turns it into trees with a
//! seeded Poisson disc scatter that keeps clear of the road, the kerbs, the pit lane,
//! the drivable areas and the walls ([`Keepout`]), so the same file always gives the
//! same trees and they follow every layout edit.

pub mod autoplace;
mod band;
pub mod custom;
mod glyphs;
mod keepout;
pub mod library;
mod mesh;
mod rng;
mod road_height;
mod scatter;
mod species;
mod structure;
mod structure_kind;

pub use band::{
    DEFAULT_CLEAR_M, DEFAULT_DENSITY_PER_HA, DEFAULT_DEPTH_M, DEFAULT_FROM_ROAD_M,
    DEFAULT_MIN_SPACING_M, MAX_CLEAR_M, MAX_DENSITY_PER_HA, MAX_DEPTH_M, MAX_FROM_ROAD_M,
    MAX_HEIGHT_SCALE, MAX_MIN_SPACING_M, MAX_TREE_BANDS, MAX_TREE_SEED, MIN_DENSITY_PER_HA,
    MIN_DEPTH_M, MIN_HEIGHT_SCALE, MIN_MIN_SPACING_M, SpeciesMix, TREE_BAND_ID_PREFIX, TreeBand,
    TreeError,
};
pub use glyphs::{
    GLYPH_GAP, GLYPH_WIDTH, MAX_FACE_CHARS, can_draw, glyph, text_strokes, text_width,
};
pub use keepout::{Keepout, ROAD_CLEAR_M, WALL_CLEAR_M};
pub use mesh::{
    CARDS_PER_TREE, Chunk, TREE_CHUNK_M, TREE_SINK_M, TREE_VERTICES, add_tree, chunk_of,
    tree_meshes,
};
pub use rng::{SeededRng, tree_id};
pub use road_height::road_heights;
pub use scatter::{
    ATTEMPTS_PER_TREE, BandWall, MAX_TREES_PER_BAND, MAX_TREES_PER_TRACK, ScatterInput, Tree,
    band_span, scatter_band,
};
pub use species::TreeSpecies;
pub use structure::{
    DEFAULT_BANNER_TEXT, DEFAULT_BOARD_TEXT, DEFAULT_COLLIDES, DEFAULT_INK, DEFAULT_ON_ROAD,
    DEFAULT_PAPER, DecorCategory, DecorOrigin, DefaultSize, GANTRY_BEAM_M, GANTRY_POST_M,
    GRANDSTAND_TIERS, MAX_STRUCTURE_FOOTPRINT_M, MAX_STRUCTURE_HEIGHT_M, MAX_STRUCTURES,
    MIN_STRUCTURE_SIZE_M, STRUCTURE_ID_PREFIX, STRUCTURE_MESH_PREFIX, STRUCTURE_SINK_M, SignFace,
    Structure, StructureError, StructureKind, is_colour, sign_panel, structure_beams,
    structure_beams_lod, structure_mesh_names, structure_mesh_names_lod,
};
