//! Unit tests for `map.ini` generation.

use super::*;

#[test]
fn matches_mugellos_layout() {
    // Same keys, same order, CRLF endings.
    let text = map_ini(&MapPlacement {
        width: 1495.5,
        height: 627.0,
        margin: 20.0,
        scale_factor: 1.0,
        max_size: 1600.0,
        x_offset: 796.5,
        z_offset: 314.0,
        drawing_size: 10.0,
    });
    assert_eq!(
        text,
        "[PARAMETERS]\r\nWIDTH=1495.5\r\nHEIGHT=627\r\nMARGIN=20\r\nSCALE_FACTOR=1\r\nMAX_SIZE=1600\r\nX_OFFSET=796.5\r\nZ_OFFSET=314\r\nDRAWING_SIZE=10\r\n"
    );
}
