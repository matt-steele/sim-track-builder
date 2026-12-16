//! Unit tests for the parent module.
use std::io::Cursor;

use super::*;
use crate::dem::crs::Crs;
use crate::dem::test_tiff::{Sample, TestTiff};

/// A 6 by 5 test image west of Greenwich at 0.001 degree pixels.
fn small() -> TestTiff {
    TestTiff::geographic(6, 5, (-1.0, 51.0), 0.001, |c, r| (c + 10 * r) as f32)
}

/// Opens `tiff`.
fn open(tiff: &TestTiff) -> Result<DemFile<Cursor<Vec<u8>>>, DemError> {
    DemFile::open(Cursor::new(tiff.bytes()))
}

#[test]
fn limits_are_tight() {
    let l = limits();
    assert_eq!(l.decoding_buffer_size, MAX_CHUNK_BYTES);
    assert_eq!(l.intermediate_buffer_size, MAX_CHUNK_BYTES);
    assert_eq!(l.ifd_value_size, MAX_TAG_BYTES);
}

#[test]
fn decode_error_names_the_limit() {
    assert!(matches!(
        decode_error(tiff::TiffError::LimitsExceeded),
        DemError::TooLarge(_)
    ));
    let other = tiff::TiffError::FormatError(tiff::TiffFormatError::InvalidTag);
    assert!(matches!(decode_error(other), DemError::Unreadable(_)));
}

#[test]
fn parse_nodata_reads_gdal_text() {
    assert_eq!(parse_nodata("-32768"), Some(-32768.0));
    assert_eq!(parse_nodata(" -9999\0"), Some(-9999.0));
    assert!(parse_nodata("nan").unwrap().is_nan());
    assert_eq!(parse_nodata("none"), None);
}

#[test]
fn open_reads_the_description() {
    let mut tiff = small();
    tiff.nodata = Some("-9999".to_owned());
    let dem = open(&tiff).unwrap();
    assert_eq!((dem.width, dem.height), (6, 5));
    assert_eq!(dem.keys.crs, Crs::Geographic);
    assert_eq!(dem.nodata, Some(-9999.0));
    assert_eq!((dem.georef.x0, dem.georef.y0), (-1.0, 51.0));
    assert_eq!(dem.georef.dy, -0.001);
    assert!(format!("{dem:?}").contains("DemFile"));
}

#[test]
fn open_refuses_files_that_are_not_elevation_maps() {
    assert!(matches!(
        DemFile::open(Cursor::new(b"not a tiff".to_vec())),
        Err(DemError::Unreadable(_))
    ));
    let mut colour = small();
    colour.samples = 3;
    assert!(matches!(open(&colour), Err(DemError::NotElevation)));
    let mut plain = small();
    plain.geokeys = None;
    assert!(matches!(open(&plain), Err(DemError::NoGeoreference)));
    let mut no_tie = small();
    no_tie.tiepoint = None;
    assert!(matches!(open(&no_tie), Err(DemError::NoGeoreference)));
    let mut british = small();
    british.geokeys = Some(vec![(1024, 1), (3072, 27700)]);
    assert!(matches!(
        open(&british),
        Err(DemError::UnsupportedProjection(_))
    ));
}

#[test]
fn open_refuses_huge_images() {
    let mut huge = small();
    huge.width = MAX_SIDE_PX + 1;
    huge.height = 1;
    huge.strip_rows = 1;
    huge.values = vec![0.0; huge.width as usize];
    assert!(matches!(open(&huge), Err(DemError::TooLarge(_))));
}

#[test]
fn integer_files_open_too() {
    let mut ints = small();
    ints.sample = Sample::I16;
    assert_eq!(open(&ints).unwrap().sample_bytes, 2);
    ints.sample = Sample::U8;
    assert_eq!(open(&ints).unwrap().sample_bytes, 1);
    assert_eq!(open(&small()).unwrap().sample_bytes, 4);
}

#[test]
fn samples_packed_below_a_byte_are_refused() {
    let mut packed = small();
    packed.sample = Sample::U4;
    let e = open(&packed).unwrap_err();
    assert!(matches!(e, DemError::Unreadable(_)));
    assert!(e.to_string().contains("4-bit"), "{e}");
    assert_eq!(SAMPLE_BITS, [8, 16, 32, 64]);
}
