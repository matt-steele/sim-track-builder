//! Textures: a small RGBA image type, the DDS encoder AC loads, and the
//! procedural road and grass textures the first export ships with.

mod barrier;
mod cutout;
mod dds;
mod diffusion;
mod ground_material;
mod ground_variation;
mod image;
mod layers;
mod library;
mod neutral_detail;
mod png;
mod procedural;
mod trees;

pub use barrier::{armco, concrete, fence, tyres};
pub use cutout::{cutout_mips, encode_dds_cutout};
pub use dds::{DdsError, DdsFormat, dds_file_size, decode_dds, encode_dds, encode_dds_as};
pub use diffusion::{crash, crash_ad, standoff};
pub use ground_material::{GroundLook, GroundMaterial, hex_of, parse_hex};
pub use ground_variation::{drift, flatten};
pub use image::{Image, ImageError, MAX_SIDE};
pub use layers::{FLAT_NORMAL, flat, grain, normal_map, with_alpha};
pub use library::{LibraryTexture, MANIFEST_JSON, REQUIRED_LICENCE};
pub use neutral_detail::{NEUTRAL_MEAN, neutral};
pub use png::{PngError, decode_png, encode_png};
pub use procedural::{asphalt, grass, gravel, kerb, kerb_atlas, runoff, sand};
pub use trees::{TREE_ATLAS_CELLS, TREE_CELL_INSET, tree_atlas, tree_cell};
