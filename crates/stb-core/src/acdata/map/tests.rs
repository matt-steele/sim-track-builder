//! Unit tests for `map.ini` generation.

use super::*;

/// A placement with Mugello-like numbers.
fn placement() -> MapPlacement {
    MapPlacement {
        width: 1495.5,
        height: 627.0,
        margin: 20.0,
        scale_factor: 1.0,
        max_size: 1600.0,
        x_offset: 796.5,
        z_offset: 314.0,
        drawing_size: 10.0,
    }
}

#[test]
fn matches_mugellos_layout() {
    // Same keys, same order, CRLF endings.
    let text = map_ini(&placement()).unwrap();
    assert_eq!(
        text,
        "[PARAMETERS]\r\nWIDTH=1495.5\r\nHEIGHT=627\r\nMARGIN=20\r\nSCALE_FACTOR=1\r\nMAX_SIZE=1600\r\nX_OFFSET=796.5\r\nZ_OFFSET=314\r\nDRAWING_SIZE=10\r\n"
    );
}

#[test]
fn refuses_nonsense_numbers() {
    // A zero width, a NaN offset, and an infinite margin are all errors.
    let with = |f: &dyn Fn(&mut MapPlacement)| {
        let mut p = placement();
        f(&mut p);
        map_ini(&p)
    };
    assert_eq!(
        with(&|p| p.width = 0.0),
        Err(DataError::BadNumber("map width"))
    );
    assert!(with(&|p| p.x_offset = f64::NAN).is_err());
    assert!(with(&|p| p.margin = f64::INFINITY).is_err());
    assert!(with(&|p| p.margin = -3.0).is_ok());
}
