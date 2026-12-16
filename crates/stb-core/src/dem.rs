//! Elevation files (T-058): reading real ground heights from a GeoTIFF, the format
//! national mapping agencies and global height models (SRTM, Copernicus, USGS 3DEP)
//! publish.
//!
//! The file is opened ([`DemFile`]), its map projection is read from its GeoTIFF keys
//! ([`Crs`]), and only the part round the track is decoded ([`PixelWindow`]). The
//! track's plan is a flat plane touching the earth at the track's place ([`geodesy`]),
//! so each plan point is placed on the file's map and its height read there
//! ([`import`](import::import_heights)).
//!
//! Every file is untrusted: sizes and memory are bounded before anything is decoded,
//! and decoding itself is done by the `tiff` crate under tight limits.

mod crs;
mod error;
pub mod geodesy;
mod georef;
mod import;
mod raster;
mod sample;
#[cfg(test)]
pub(crate) mod test_tiff;
mod window;

pub use crs::{Crs, GeoKeys, key_value, read_geokeys, unit_metres, utm_of};
pub use error::DemError;
pub use georef::Georef;
pub use import::{
    ImportSpec, ImportedHeights, MAX_IMPORT_RELIEF_M, MAX_IMPORT_SPACING_M, MIN_COVERED_SHARE,
    MIN_IMPORT_SPACING_M, check_relief, file_spacing_m, grid_size, import_heights, plan_to_true,
    window_of,
};
pub use raster::{
    DemFile, MAX_CHUNK_BYTES, MAX_SIDE_PX, MAX_TAG_BYTES, SAMPLE_BITS, decode_error, limits,
    parse_nodata,
};
pub use sample::{Values, fill_gaps};
pub use window::{
    MAX_DECODE_BYTES, MAX_PLAUSIBLE_HEIGHT_M, MAX_WINDOW_VALUES, PixelWindow, check_decode_budget,
    chunks_crossing, copy_overlap, height_of, value_at,
};
