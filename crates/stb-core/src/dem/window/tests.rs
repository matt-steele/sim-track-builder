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
fn value_at_reads_every_sample_type_in_place() {
    assert_eq!(value_at(&DecodingResult::U8(vec![1]), 0), Some(1.0));
    assert_eq!(value_at(&DecodingResult::U16(vec![2]), 0), Some(2.0));
    assert_eq!(value_at(&DecodingResult::U32(vec![3]), 0), Some(3.0));
    assert_eq!(value_at(&DecodingResult::U64(vec![4]), 0), Some(4.0));
    assert_eq!(
        value_at(&DecodingResult::F16(vec![5_i8.into()]), 0),
        Some(5.0)
    );
    assert_eq!(value_at(&DecodingResult::F32(vec![6.5]), 0), Some(6.5));
    assert_eq!(
        value_at(&DecodingResult::F64(vec![0.0, 7.25]), 1),
        Some(7.25)
    );
    assert_eq!(value_at(&DecodingResult::I8(vec![-8]), 0), Some(-8.0));
    assert_eq!(value_at(&DecodingResult::I16(vec![-9]), 0), Some(-9.0));
    assert_eq!(value_at(&DecodingResult::I32(vec![-10]), 0), Some(-10.0));
    assert_eq!(value_at(&DecodingResult::I64(vec![-11]), 0), Some(-11.0));
    assert_eq!(value_at(&DecodingResult::U8(vec![1]), 1), None);
}

#[test]
fn check_decode_budget_names_the_amount() {
    assert!(check_decode_budget(MAX_DECODE_BYTES).is_ok());
    let over = check_decode_budget(MAX_DECODE_BYTES + (1 << 20)).unwrap_err();
    assert!(matches!(over, DemError::TooLarge(_)));
    assert!(
        over.to_string()
            .contains(&format!("{} MB", (MAX_DECODE_BYTES >> 20) + 1))
    );
}

#[test]
fn copy_overlap_copies_only_the_shared_part() {
    // A 4 by 3 chunk at (2, 1) against a 3 by 3 window at (4, 2).
    let chunk = DecodingResult::U8((0..12).collect());
    let window = PixelWindow {
        col0: 4,
        row0: 2,
        cols: 3,
        rows: 3,
    };
    let mut out = vec![f32::NAN; 9];
    copy_overlap(&chunk, (4, 3), (2, 1), window, &mut out, |v| v as f32 * 2.0);
    // Chunk columns 2 and 3 of rows 1 and 2 land in the window's first two columns.
    assert_eq!(&out[0..2], &[12.0, 14.0]);
    assert_eq!(&out[3..5], &[20.0, 22.0]);
    assert!(out[2].is_nan() && out[6..].iter().all(|v| v.is_nan()));
    // A chunk shorter than it says leaves the missing values alone.
    let mut out = vec![f32::NAN; 9];
    copy_overlap(
        &DecodingResult::U8(vec![1; 9]),
        (4, 3),
        (2, 1),
        window,
        &mut out,
        |v| v as f32,
    );
    assert!(out[4].is_nan());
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
fn read_window_reads_bytes() {
    let mut tiff = image(8, 8);
    tiff.sample = Sample::U8;
    tiff.values = (0..64).map(|v| v as f32).collect();
    let window = PixelWindow {
        col0: 1,
        row0: 2,
        cols: 2,
        rows: 2,
    };
    assert_eq!(read(&tiff, window).unwrap(), [17.0, 18.0, 25.0, 26.0]);
}

/// A file of `rows` one-row strips `width` wide that all point at one small Deflate
/// stream, as a hostile file may: a few kilobytes that decode to `width * rows` floats.
fn repeated_strips(width: u32, rows: u32) -> TestTiff {
    let mut tiff = TestTiff::geographic(width, 1, (-1.0, 51.0), 0.001, |c, _| (c % 16) as f32);
    tiff.height = rows;
    tiff.strip_rows = 1;
    tiff.deflate = true;
    tiff.repeat_first_chunk = true;
    tiff
}

#[test]
fn read_window_refuses_too_much_decoding_before_doing_it() {
    // A thin window down the file crosses every strip: over the budget.
    let (width, rows) = (1 << 16, 1100);
    assert!(u64::from(width) * u64::from(rows) * 4 > MAX_DECODE_BYTES);
    let tiff = repeated_strips(width, rows);
    assert!(tiff.bytes().len() < 64 << 10);
    let tall = PixelWindow {
        col0: 5,
        row0: 0,
        cols: 2,
        rows,
    };
    let refused = read(&tiff, tall).unwrap_err();
    assert!(refused.to_string().contains("MB"), "{refused}");
    // A short window of the same file is well inside the budget.
    let short = PixelWindow { rows: 3, ..tall };
    assert_eq!(read(&tiff, short).unwrap(), [5.0, 6.0, 5.0, 6.0, 5.0, 6.0]);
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
