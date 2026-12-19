//! The road surface grid (STBG-18, STBG-FR-25): the road's height and surface id on a grid
//! in track space, `s` along the racing line and `t` across it. This module is the binary
//! layout (docs/stbg/0.2.0/FORMAT.md, Road surface); [`sample`] reads it at a point and
//! [`build`] fills it from the finished road.

pub mod build;
pub mod sample;

use std::fmt;

/// The file's magic bytes.
pub const MAGIC: [u8; 4] = *b"STBR";
/// Layout major version.
pub const LAYOUT_MAJOR: u16 = 0;
/// Layout minor version.
pub const LAYOUT_MINOR: u16 = 1;
/// Bytes before the height data.
pub const HEADER_LEN: usize = 16;
/// The surface id of a cell off the road.
pub const NO_SURFACE: u8 = u8::MAX;
/// The most cells a grid may hold (80 MB of data), so a bad header cannot ask for more.
pub const MAX_CELLS: u64 = 16_000_000;
/// Bytes per cell: an f32 height and a u8 surface id.
const BYTES_PER_CELL: u64 = 5;
/// Bytes per height.
const HEIGHT_BYTES: usize = 4;

/// The grid's data: every cell's height offset and surface id, `columns * rows` of each, with
/// cell `(c, r)` at index `c * rows + r`.
#[derive(Clone, PartialEq)]
pub struct RoadGrid {
    /// Cells along the lap.
    pub columns: u32,
    /// Cells across the road.
    pub rows: u32,
    /// Road height minus the racing line's height at the same `s`, metres.
    pub heights: Vec<f32>,
    /// Index into the manifest's `surfaces`, or [`NO_SURFACE`].
    pub surfaces: Vec<u8>,
}

impl fmt::Debug for RoadGrid {
    /// Prints the size only: the cell arrays can hold millions of values.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "RoadGrid({} x {})", self.columns, self.rows)
    }
}

/// The exact file size for a grid of `columns` by `rows`.
#[must_use]
pub fn expected_len(columns: u32, rows: u32) -> u64 {
    HEADER_LEN as u64 + BYTES_PER_CELL * u64::from(columns) * u64::from(rows)
}

impl RoadGrid {
    /// The index of cell `(column, row)`.
    #[must_use]
    pub fn index(&self, column: u32, row: u32) -> usize {
        column as usize * self.rows as usize + row as usize
    }

    /// Writes the file: header, then heights, then surface ids.
    #[must_use]
    pub fn encode(&self) -> Vec<u8> {
        // Little-endian throughout, so the runtime reads it without conversion.
        let mut bytes = Vec::with_capacity(expected_len(self.columns, self.rows) as usize);
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&LAYOUT_MAJOR.to_le_bytes());
        bytes.extend_from_slice(&LAYOUT_MINOR.to_le_bytes());
        bytes.extend_from_slice(&self.columns.to_le_bytes());
        bytes.extend_from_slice(&self.rows.to_le_bytes());
        for height in &self.heights {
            bytes.extend_from_slice(&height.to_le_bytes());
        }
        bytes.extend_from_slice(&self.surfaces);
        bytes
    }

    /// Reads a whole file, checking the header, the size and that every height is finite.
    ///
    /// # Errors
    /// What is wrong with the file, in words.
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        // Header first: its counts say how long the rest must be.
        let (columns, rows) = read_header(bytes)?;
        let cells = u64::from(columns) * u64::from(rows);
        if bytes.len() as u64 != expected_len(columns, rows) {
            return Err(format!(
                "is {} bytes, expected {} for {columns} x {rows} cells",
                bytes.len(),
                expected_len(columns, rows)
            ));
        }
        let split = HEADER_LEN + cells as usize * HEIGHT_BYTES;
        let heights: Vec<f32> = bytes[HEADER_LEN..split]
            .chunks_exact(HEIGHT_BYTES)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        if let Some(at) = heights.iter().position(|h| !h.is_finite()) {
            return Err(format!("has a height that is not finite at cell {at}"));
        }
        Ok(Self {
            columns,
            rows,
            heights,
            surfaces: bytes[split..].to_vec(),
        })
    }
}

/// Reads the header's column and row counts.
///
/// # Errors
/// A short file, wrong magic or layout version, or a grid over [`MAX_CELLS`].
pub fn read_header(bytes: &[u8]) -> Result<(u32, u32), String> {
    // Bounds first so the slices below cannot panic.
    if bytes.len() < HEADER_LEN {
        return Err(format!("is {} bytes, shorter than its header", bytes.len()));
    }
    if bytes[..4] != MAGIC {
        return Err("is not a road surface file (magic is not STBR)".into());
    }
    let major = u16::from_le_bytes([bytes[4], bytes[5]]);
    if major != LAYOUT_MAJOR {
        return Err(format!(
            "has layout major version {major}, expected {LAYOUT_MAJOR}"
        ));
    }
    let word =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let (columns, rows) = (word(8), word(12));
    if u64::from(columns) * u64::from(rows) > MAX_CELLS {
        return Err(format!(
            "{columns} x {rows} cells is over the {MAX_CELLS} limit"
        ));
    }
    Ok((columns, rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 2 x 3 grid with distinct values.
    pub fn grid() -> RoadGrid {
        RoadGrid {
            columns: 2,
            rows: 3,
            heights: vec![0.0, 0.1, 0.2, 0.3, 0.4, 0.5],
            surfaces: vec![0, 0, NO_SURFACE, 0, 1, NO_SURFACE],
        }
    }

    #[test]
    fn encode_and_decode_round_trip_with_the_documented_size() {
        let bytes = grid().encode();
        assert_eq!(bytes.len() as u64, expected_len(2, 3));
        assert_eq!(&bytes[..4], b"STBR");
        assert_eq!(RoadGrid::decode(&bytes).expect("decodes"), grid());
    }

    #[test]
    fn index_runs_along_each_cross_section() {
        assert_eq!(grid().index(1, 2), 5);
        assert_eq!(grid().index(0, 1), 1);
    }

    #[test]
    fn read_header_names_each_problem() {
        let good = grid().encode();
        assert_eq!(read_header(&good), Ok((2, 3)));
        assert!(read_header(&good[..8]).unwrap_err().contains("shorter"));
        let mut bad = good.clone();
        bad[0] = b'X';
        assert!(read_header(&bad).unwrap_err().contains("STBR"));
        let mut bad = good.clone();
        bad[4] = 1;
        assert!(read_header(&bad).unwrap_err().contains("major"));
        let mut bad = good;
        bad[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(read_header(&bad).unwrap_err().contains("limit"));
    }

    #[test]
    fn decode_refuses_a_wrong_length_and_a_non_finite_height() {
        let good = grid().encode();
        assert!(
            RoadGrid::decode(&good[..good.len() - 1])
                .unwrap_err()
                .contains("expected")
        );
        let mut nan = good;
        nan[HEADER_LEN..HEADER_LEN + 4].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(RoadGrid::decode(&nan).unwrap_err().contains("not finite"));
    }

    #[test]
    fn debug_prints_the_size_only() {
        assert_eq!(format!("{:?}", grid()), "RoadGrid(2 x 3)");
    }
}
