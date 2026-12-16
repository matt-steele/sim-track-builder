//! An elevation file opened for reading: its size, where it lies, its projection and
//! its "no data" value, read from the TIFF and GeoTIFF tags. The heights themselves are
//! read later, only for the part the track needs ([`window`](super::window)).
//!
//! The file is untrusted. The decoder (the `tiff` crate) runs with small limits on tag
//! sizes and on the memory one strip or tile may take, and the image's size is bounded.

use std::io::{Read, Seek};

use tiff::ColorType;
use tiff::decoder::{Decoder, Limits};
use tiff::tags::Tag;

use super::crs::{GeoKeys, read_geokeys};
use super::error::DemError;
use super::georef::Georef;

/// Most columns or rows an elevation file may have: far beyond any real tile, it only
/// keeps index arithmetic safe.
pub const MAX_SIDE_PX: u32 = 1 << 20;
/// Most memory one decoded strip or tile may take, bytes, in the file's own sample type
/// (the window reader copies only the values it needs out of it).
pub const MAX_CHUNK_BYTES: usize = 64 << 20;
/// Sample sizes, bits, the reader takes: smaller ones come packed several to a byte.
pub const SAMPLE_BITS: [u8; 4] = [8, 16, 32, 64];
/// Most bytes one tag's value may take (strip and tile offset tables are the largest).
pub const MAX_TAG_BYTES: usize = 8 << 20;

/// An elevation file, open and described.
#[derive(Debug)]
pub struct DemFile<R: Read + Seek> {
    /// The decoder, positioned at the first image.
    pub(super) decoder: Decoder<R>,
    /// Columns.
    pub width: u32,
    /// Rows.
    pub height: u32,
    /// Where the pixels lie on the map.
    pub georef: Georef,
    /// The projection and units.
    pub keys: GeoKeys,
    /// The value the file uses for "no height here", if any.
    pub nodata: Option<f64>,
    /// Bytes per height value.
    pub sample_bytes: u8,
}

/// The decoder limits used for untrusted elevation files.
#[must_use]
pub fn limits() -> Limits {
    // Start from no limits and set each one, so none is left at a large default.
    let mut limits = Limits::unlimited();
    limits.decoding_buffer_size = MAX_CHUNK_BYTES;
    limits.intermediate_buffer_size = MAX_CHUNK_BYTES;
    limits.ifd_value_size = MAX_TAG_BYTES;
    limits
}

/// Maps a decoder error to a [`DemError`], naming the limits when it hit one.
#[must_use]
pub fn decode_error(e: tiff::TiffError) -> DemError {
    // A limit is about size, which the user can do something about.
    match e {
        tiff::TiffError::LimitsExceeded => DemError::TooLarge(format!(
            "a strip or tile is larger than {} MB",
            MAX_CHUNK_BYTES >> 20
        )),
        other => DemError::from(other),
    }
}

/// Parses a GDAL "no data" text such as `-32768` or `nan`.
#[must_use]
pub fn parse_nodata(text: &str) -> Option<f64> {
    // GDAL writes the number as text, sometimes with a trailing NUL or spaces.
    text.trim_matches(|c: char| c == '\0' || c.is_whitespace())
        .parse()
        .ok()
}

impl<R: Read + Seek> DemFile<R> {
    /// Opens the first image of the TIFF in `reader` and reads its description.
    ///
    /// # Errors
    /// A [`DemError`] for a file that is not a readable single-band GeoTIFF of
    /// [`SAMPLE_BITS`] samples in a known projection, or is larger than [`MAX_SIDE_PX`] on
    /// a side.
    pub fn open(reader: R) -> Result<Self, DemError> {
        // Step 1: the decoder with tight limits, and the image's size and kind.
        let mut decoder = Decoder::new(reader)
            .map_err(decode_error)?
            .with_limits(limits());
        let (width, height) = decoder.dimensions().map_err(decode_error)?;
        if width > MAX_SIDE_PX || height > MAX_SIDE_PX {
            return Err(DemError::TooLarge(format!(
                "it is {width} by {height} pixels (at most {MAX_SIDE_PX} a side)"
            )));
        }
        let ColorType::Gray(bits) = decoder.colortype().map_err(decode_error)? else {
            return Err(DemError::NotElevation);
        };
        if !SAMPLE_BITS.contains(&bits) {
            return Err(DemError::Unreadable(format!(
                "{bits}-bit heights are not supported, only 8, 16, 32 or 64-bit"
            )));
        }
        // Step 2: the GeoTIFF tags.
        let mut f64s = |tag| -> Result<Option<Vec<f64>>, DemError> {
            let value = decoder.find_tag(tag).map_err(decode_error)?;
            value
                .map(|v| v.into_f64_vec().map_err(decode_error))
                .transpose()
        };
        let tiepoint = f64s(Tag::ModelTiepointTag)?;
        let scale = f64s(Tag::ModelPixelScaleTag)?;
        let matrix = f64s(Tag::ModelTransformationTag)?;
        let directory = decoder
            .find_tag(Tag::GeoKeyDirectoryTag)
            .map_err(decode_error)?;
        let directory = directory.ok_or(DemError::NoGeoreference)?;
        let keys = read_geokeys(&directory.into_u16_vec().map_err(decode_error)?)?;
        let georef = Georef::from_tags(
            tiepoint.as_deref(),
            scale.as_deref(),
            matrix.as_deref(),
            keys.pixel_is_point,
        )?;
        // Step 3: the "no data" value, which GDAL keeps as text.
        let nodata = decoder.find_tag(Tag::GdalNodata).map_err(decode_error)?;
        let nodata = nodata
            .and_then(|v| v.into_string().ok())
            .and_then(|s| parse_nodata(&s));
        Ok(Self {
            decoder,
            width,
            height,
            georef,
            keys,
            nodata,
            sample_bytes: bits / 8,
        })
    }
}

#[cfg(test)]
mod tests;
