//! Unit tests for the parent module.
use super::*;

#[test]
fn every_error_has_a_message() {
    let all = [
        DemError::Unreadable("bad header".to_owned()),
        DemError::NotElevation,
        DemError::NoGeoreference,
        DemError::Rotated,
        DemError::UnsupportedProjection("EPSG:27700".to_owned()),
        DemError::TooLarge("too many pixels".to_owned()),
        DemError::NoPlace,
        DemError::Outside,
        DemError::TooSparse,
        DemError::Implausible("a spike".to_owned()),
    ];
    for e in &all {
        assert!(!e.to_string().is_empty());
    }
    assert!(all[0].to_string().contains("bad header"));
    assert!(all[4].to_string().contains("EPSG:27700"));
    assert!(all[9].to_string().contains("a spike"));
}

#[test]
fn decoder_errors_become_unreadable() {
    let e = tiff::TiffError::FormatError(tiff::TiffFormatError::TiffSignatureNotFound);
    assert!(matches!(DemError::from(e), DemError::Unreadable(_)));
}
