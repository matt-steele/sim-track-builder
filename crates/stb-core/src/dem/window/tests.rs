//! Unit tests for the parent module.
use std::io::Cursor;

use super::*;
use crate::dem::test_tiff::{Sample, TestTiff};

/// A `w` by `h` image whose value is `col + 100 * row`.
fn image(w: u32, h: u32) -> TestTiff {
    TestTiff::geographic(w, h, (-1.0, 51.0), 0.001, |c, r| (c + 100 * r) as f32)
}

/// Reads `window` of `tiff`.
fn read(tiff: &TestTiff, window: PixelWindow) -> Result<Vec<f32>, DemError> {
    DemFile::open(Cursor::new(tiff.bytes()))?.read_window(window)
}

/// The expected values of `window` in an [`image`].
fn expected(window: PixelWindow) -> Vec<f32> {
    (window.row0..window.row0 + window.rows)
        .flat_map(|r| (window.col0..window.col0 + window.cols).map(move |c| (c + 100 * r) as f32))
        .collect()
}

#[test]
fn to_f64_converts_every_sample_type() {
    assert_eq!(to_f64(DecodingResult::U8(vec![1])), [1.0]);
    assert_eq!(to_f64(DecodingResult::U16(vec![2])), [2.0]);
    assert_eq!(to_f64(DecodingResult::U32(vec![3])), [3.0]);
    assert_eq!(to_f64(DecodingResult::U64(vec![4])), [4.0]);
    assert_eq!(to_f64(DecodingResult::F16(vec![5_i8.into()])), [5.0]);
    assert_eq!(to_f64(DecodingResult::F32(vec![6.5])), [6.5]);
    assert_eq!(to_f64(DecodingResult::F64(vec![7.25])), [7.25]);
    assert_eq!(to_f64(DecodingResult::I8(vec![-8])), [-8.0]);
    assert_eq!(to_f64(DecodingResult::I16(vec![-9])), [-9.0]);
    assert_eq!(to_f64(DecodingResult::I32(vec![-10])), [-10.0]);
    assert_eq!(to_f64(DecodingResult::I64(vec![-11])), [-11.0]);
}

#[test]
fn height_of_scales_and_drops_missing_values() {
    assert_eq!(height_of(100.0, None, 1.0), 100.0);
    assert_eq!(height_of(100.0, None, 0.3048), 30.48);
    assert!(height_of(-9999.0, Some(-9999.0), 1.0).is_nan());
    // A float file whose "no data" text is the f64 of a value stored as f32.
    let stored = f64::from(f32::MIN);
    assert!(height_of(stored, Some(-3.402_823_466_385_288_6e38), 1.0).is_nan());
    assert!(height_of(f64::NAN, None, 1.0).is_nan());
    assert!(height_of(-32767.0, None, 1.0).is_nan());
    assert_eq!(height_of(-420.0, Some(0.5), 1.0), -420.0);
}

#[test]
fn chunks_crossing_lists_strips_and_tiles() {
    let w = |col0, row0, cols, rows| PixelWindow {
        col0,
        row0,
        cols,
        rows,
    };
    // Strips of 4 rows across a 10-wide image.
    assert_eq!(chunks_crossing(w(2, 3, 5, 6), (10, 4), 1), [0, 1, 2]);
    // 16 px tiles, 3 to a row.
    assert_eq!(
        chunks_crossing(w(10, 10, 10, 10), (16, 16), 3),
        [0, 1, 3, 4]
    );
    assert_eq!(chunks_crossing(w(40, 0, 1, 1), (16, 16), 3), [2]);
}

#[test]
fn read_window_reads_strips() {
    let tiff = image(10, 9);
    let window = PixelWindow {
        col0: 2,
        row0: 3,
        cols: 5,
        rows: 6,
    };
    assert_eq!(read(&tiff, window).unwrap(), expected(window));
}

#[test]
fn read_window_reads_compressed_tiles_with_padding() {
    let mut tiff = image(40, 35);
    tiff.tile = Some(16);
    tiff.deflate = true;
    let window = PixelWindow {
        col0: 10,
        row0: 12,
        cols: 30,
        rows: 23,
    };
    assert_eq!(read(&tiff, window).unwrap(), expected(window));
}

#[test]
fn read_window_reads_integers_and_marks_no_data() {
    let mut tiff = image(8, 8);
    tiff.sample = Sample::I16;
    tiff.values[9] = -32768.0;
    tiff.nodata = Some("-32768".to_owned());
    let window = PixelWindow {
        col0: 0,
        row0: 0,
        cols: 3,
        rows: 3,
    };
    let got = read(&tiff, window).unwrap();
    assert!(got[4].is_nan());
    assert_eq!(got[8], 202.0);
}

#[test]
fn read_window_refuses_huge_windows() {
    let tiff = image(4, 4);
    let side = (MAX_WINDOW_VALUES as f64).sqrt() as u32 + 1;
    let window = PixelWindow {
        col0: 0,
        row0: 0,
        cols: side,
        rows: side,
    };
    assert!(matches!(read(&tiff, window), Err(DemError::TooLarge(_))));
}

#[test]
fn read_window_reports_broken_chunks() {
    let mut bytes = image(10, 9).bytes();
    // Corrupt the first strip's offset so it points past the end of the file.
    let ifd = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes([bytes[ifd], bytes[ifd + 1]]) as usize;
    for k in 0..count {
        let at = ifd + 2 + 12 * k;
        if u16::from_le_bytes([bytes[at], bytes[at + 1]]) == 273 {
            let values = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap()) as usize;
            bytes[values..values + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        }
    }
    let window = PixelWindow {
        col0: 0,
        row0: 0,
        cols: 2,
        rows: 2,
    };
    let dem = DemFile::open(Cursor::new(bytes));
    assert!(dem.and_then(|mut d| d.read_window(window)).is_err());
}
