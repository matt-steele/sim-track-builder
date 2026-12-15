//! Unit tests for the road's strip count (kept apart from `tests.rs` for its size limit).

use super::*;
use crate::track::{CentrelineSource, OvalSpec};

#[test]
fn profiled_roads_get_columns_no_wider_than_the_limit() {
    // A plain road keeps the classic strip count; a profiled one gets enough for its width.
    let line = OvalSpec::default().centreline().unwrap();
    assert_eq!(road_strips(line.frames()), ROAD_STRIPS);
    let mut columns = [0.0; crate::surface::PROFILE_COLUMNS];
    columns[0] = 0.02;
    let shaped: Vec<Frame> = line
        .frames()
        .iter()
        .map(|f| f.with_profile(crate::surface::CrossProfile::from_columns(columns)))
        .collect();
    let width = shaped[0].width();
    let strips = road_strips(&shaped);
    assert!(width / strips as f64 <= MAX_ROAD_COLUMN_M);
    assert!(width / (strips - 1) as f64 > MAX_ROAD_COLUMN_M);
}
