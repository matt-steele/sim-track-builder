//! Reading one rectangle of an elevation file's heights: only the strips or tiles that
//! cross it are decoded, one at a time, so memory stays near the rectangle's own size.
//! The work is bounded before anything is decoded: the strips or tiles crossing the
//! rectangle may hold at most [`MAX_DECODE_BYTES`] between them, however few bytes the
//! file itself takes (many strips may point at one small compressed stream).

use std::io::{Read, Seek};

use tiff::decoder::{ChunkType, DecodingResult};

use super::error::DemError;
use super::raster::{DemFile, decode_error};

/// Most heights one import may read from a file (64 MB of 32-bit values): about 4 km
/// square at 1 m a pixel.
pub const MAX_WINDOW_VALUES: u64 = 16 << 20;
/// Most bytes the strips or tiles crossing one window may decode to between them: four
/// times a full window of 32-bit values, room for strips wider than the window. It bounds
/// an import's decoding to well under a second.
pub const MAX_DECODE_BYTES: u64 = 4 * 4 * MAX_WINDOW_VALUES;
/// Heights further from sea level than this, metres, are taken as missing (fill values
/// such as -32767 that a file did not declare).
pub const MAX_PLAUSIBLE_HEIGHT_M: f64 = 12_000.0;

/// A rectangle of an image's pixels, in columns and rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelWindow {
    /// First column.
    pub col0: u32,
    /// First row.
    pub row0: u32,
    /// Columns.
    pub cols: u32,
    /// Rows.
    pub rows: u32,
}

/// Value `at` of a decoded strip or tile as a 64-bit float, read straight from the
/// decoder's own typed buffer (no whole-chunk copy); None past its end.
#[must_use]
pub fn value_at(result: &DecodingResult, at: usize) -> Option<f64> {
    // One arm per sample type the decoder returns.
    match result {
        DecodingResult::U8(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::U16(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::U32(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::U64(v) => v.get(at).map(|&x| x as f64),
        DecodingResult::F16(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::F32(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::F64(v) => v.get(at).copied(),
        DecodingResult::I8(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::I16(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::I32(v) => v.get(at).map(|&x| f64::from(x)),
        DecodingResult::I64(v) => v.get(at).map(|&x| x as f64),
    }
}

/// Refuses decoding `bytes` for one window when that is over [`MAX_DECODE_BYTES`].
///
/// # Errors
/// [`DemError::TooLarge`] naming the amount, when it is over the budget.
pub fn check_decode_budget(bytes: u64) -> Result<(), DemError> {
    // Name both amounts in megabytes, so the user can tell how far over it is.
    if bytes <= MAX_DECODE_BYTES {
        return Ok(());
    }
    Err(DemError::TooLarge(format!(
        "its strips or tiles round the track hold {} MB (at most {} MB; use a tiled file or cut it down to the area)",
        bytes >> 20,
        MAX_DECODE_BYTES >> 20
    )))
}

/// Copies the part of one decoded chunk (`size` pixels, its top-left at image pixel
/// `origin`) that falls inside `window` into `out` (laid out as the window), through
/// `convert`; only the overlapping values are read.
pub fn copy_overlap(
    chunk: &DecodingResult,
    size: (u32, u32),
    origin: (u32, u32),
    window: PixelWindow,
    out: &mut [f32],
    convert: impl Fn(f64) -> f32,
) {
    // The overlap of the chunk and the window, row by row.
    let cols = origin.0.max(window.col0)..(origin.0 + size.0).min(window.col0 + window.cols);
    let rows = origin.1.max(window.row0)..(origin.1 + size.1).min(window.row0 + window.rows);
    for row in rows {
        for col in cols.clone() {
            let at = (row - origin.1) as usize * size.0 as usize + (col - origin.0) as usize;
            let Some(raw) = value_at(chunk, at) else {
                continue;
            };
            let to =
                (row - window.row0) as usize * window.cols as usize + (col - window.col0) as usize;
            out[to] = convert(raw);
        }
    }
}

/// `raw` as a height in metres, or NaN when it is missing: the file's "no data" value
/// (also as the nearest 32-bit float, as files often store it), not a number, or
/// implausibly far from sea level.
#[must_use]
#[allow(clippy::float_cmp)] // "No data" is an exact value: nearby real heights are not missing.
pub fn height_of(raw: f64, nodata: Option<f64>, scale: f64) -> f32 {
    // Compare in the file's own units, then scale.
    let missing = nodata.is_some_and(|n| raw == n || raw == f64::from(n as f32));
    let metres = raw * scale;
    if missing || !metres.is_finite() || metres.abs() > MAX_PLAUSIBLE_HEIGHT_M {
        f32::NAN
    } else {
        metres as f32
    }
}

/// The indexes of the chunks crossing `window`, for chunks `chunk` pixels in size laid
/// out `across` to a row of chunks.
#[must_use]
pub fn chunks_crossing(window: PixelWindow, chunk: (u32, u32), across: u32) -> Vec<u32> {
    // The chunk columns and rows the window spans.
    let (c0, c1) = (
        window.col0 / chunk.0,
        (window.col0 + window.cols - 1) / chunk.0,
    );
    let (r0, r1) = (
        window.row0 / chunk.1,
        (window.row0 + window.rows - 1) / chunk.1,
    );
    (r0..=r1)
        .flat_map(|r| (c0..=c1).map(move |c| r * across + c))
        .collect()
}

impl<R: Read + Seek> DemFile<R> {
    /// The heights in `window` (which must lie inside the image), row by row, in metres;
    /// missing heights are NaN.
    ///
    /// # Errors
    /// [`DemError::TooLarge`] for a window over [`MAX_WINDOW_VALUES`] or chunks over
    /// [`MAX_DECODE_BYTES`], or a decoder failure.
    pub fn read_window(&mut self, window: PixelWindow) -> Result<Vec<f32>, DemError> {
        // Step 1: bound the memory, then lay out the chunks.
        let count = u64::from(window.cols) * u64::from(window.rows);
        if count > MAX_WINDOW_VALUES {
            return Err(DemError::TooLarge(format!(
                "the track's area is {} by {} pixels of it (at most {MAX_WINDOW_VALUES} pixels; use a coarser file)",
                window.cols, window.rows
            )));
        }
        let chunk = self.decoder.chunk_dimensions();
        let across = match self.decoder.get_chunk_type() {
            ChunkType::Strip => 1,
            ChunkType::Tile => self.width.div_ceil(chunk.0),
        };
        let chunk = match self.decoder.get_chunk_type() {
            ChunkType::Strip => (self.width, chunk.1),
            ChunkType::Tile => chunk,
        };
        // Step 2: bound the decoding work before any of it is done.
        let chunks = chunks_crossing(window, chunk, across);
        let pixels: u64 = chunks
            .iter()
            .map(|&i| {
                let (w, h) = self.decoder.chunk_data_dimensions(i);
                u64::from(w) * u64::from(h)
            })
            .sum();
        check_decode_budget(pixels.saturating_mul(u64::from(self.sample_bytes)))?;
        // Step 3: decode each crossing chunk and copy its part of the window.
        let (nodata, scale) = (self.nodata, self.keys.vertical_scale);
        let mut out = vec![f32::NAN; count as usize];
        for index in chunks {
            let size = self.decoder.chunk_data_dimensions(index);
            let decoded = self.decoder.read_chunk(index).map_err(decode_error)?;
            let origin = ((index % across) * chunk.0, (index / across) * chunk.1);
            copy_overlap(&decoded, size, origin, window, &mut out, |raw| {
                height_of(raw, nodata, scale)
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
