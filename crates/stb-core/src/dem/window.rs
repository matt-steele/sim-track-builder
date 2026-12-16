//! Reading one rectangle of an elevation file's heights: only the strips or tiles that
//! cross it are decoded, one at a time, so memory stays near the rectangle's own size.

use std::io::{Read, Seek};

use tiff::decoder::{ChunkType, DecodingResult};

use super::error::DemError;
use super::raster::{DemFile, decode_error};

/// Most heights one import may read from a file (64 MB of 32-bit values): about 4 km
/// square at 1 m a pixel.
pub const MAX_WINDOW_VALUES: u64 = 16 << 20;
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

/// Every value of a decoded strip or tile as a 64-bit float.
#[must_use]
pub fn to_f64(result: DecodingResult) -> Vec<f64> {
    // One arm per sample type the decoder returns.
    match result {
        DecodingResult::U8(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::U16(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::U32(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::U64(v) => v.into_iter().map(|x| x as f64).collect(),
        DecodingResult::F16(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::F32(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::F64(v) => v,
        DecodingResult::I8(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::I16(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::I32(v) => v.into_iter().map(f64::from).collect(),
        DecodingResult::I64(v) => v.into_iter().map(|x| x as f64).collect(),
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
    /// [`DemError::TooLarge`] for a window over [`MAX_WINDOW_VALUES`], or a decoder failure.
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
        // Step 2: decode each crossing chunk and copy its part of the window.
        let mut out = vec![f32::NAN; count as usize];
        for index in chunks_crossing(window, chunk, across) {
            let (w, h) = self.decoder.chunk_data_dimensions(index);
            let values = to_f64(self.decoder.read_chunk(index).map_err(decode_error)?);
            let origin = ((index % across) * chunk.0, (index / across) * chunk.1);
            self.copy_chunk(&values, (w, h), origin, window, &mut out);
        }
        Ok(out)
    }

    /// Copies the part of one decoded chunk (`size` pixels, its top-left at image pixel
    /// `origin`) that falls inside `window` into `out`, converting to metres.
    fn copy_chunk(
        &self,
        values: &[f64],
        size: (u32, u32),
        origin: (u32, u32),
        window: PixelWindow,
        out: &mut [f32],
    ) {
        // The overlap of the chunk and the window, row by row.
        let cols = origin.0.max(window.col0)..(origin.0 + size.0).min(window.col0 + window.cols);
        let rows = origin.1.max(window.row0)..(origin.1 + size.1).min(window.row0 + window.rows);
        for row in rows {
            for col in cols.clone() {
                let at = ((row - origin.1) * size.0 + (col - origin.0)) as usize;
                let Some(&raw) = values.get(at) else { continue };
                let to = (row - window.row0) as usize * window.cols as usize
                    + (col - window.col0) as usize;
                out[to] = height_of(raw, self.nodata, self.keys.vertical_scale);
            }
        }
    }
}

#[cfg(test)]
mod tests;
