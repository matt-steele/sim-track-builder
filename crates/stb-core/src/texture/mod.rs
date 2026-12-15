//! Textures: a small RGBA image type, the DDS encoder AC loads, and the
//! procedural road and grass textures the first export ships with.

mod dds;
mod image;
mod procedural;

pub use dds::{DdsError, decode_dds, encode_dds};
pub use image::{Image, ImageError, MAX_SIDE};
pub use procedural::{asphalt, grass};
