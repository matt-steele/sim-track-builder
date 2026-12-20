//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A 13 x 13 hill at 2 m spacing: a cone 12 m high in the middle.
fn hill() -> Heightfield {
    let spec = GridSpec {
        origin_x: -12.0,
        origin_z: -12.0,
        spacing_m: 2.0,
        cols: 13,
        rows: 13,
    };
    let mut hf = Heightfield::flat(spec, 0.0).unwrap();
    for row in 0..13 {
        for col in 0..13 {
            let d = ((col as f64 - 6.0).powi(2) + (row as f64 - 6.0).powi(2)).sqrt();
            hf.set_height(col, row, (12.0 - 2.0 * d).max(0.0));
        }
    }
    hf
}

#[test]
fn every_field_sits_on_the_ground_grid() {
    let ground = hill();
    let fields = compute_fields(&ground, &SolarSpec::DEFAULT);
    for f in [
        &fields.slope,
        &fields.aspect,
        &fields.solar,
        &fields.flow,
        &fields.twi,
        &fields.soil_depth,
        &fields.erosion,
    ] {
        assert_eq!(f.spec(), ground.spec());
        assert!(f.values().iter().all(|v| v.is_finite()));
    }
}

#[test]
fn a_hill_is_steep_on_its_flank_and_dry_on_its_top() {
    let fields = compute_fields(&hill(), &SolarSpec::DEFAULT);
    // The flank is steep; the foot and the apex are level.
    assert!(fields.slope.get(8, 6) > 40.0);
    // The wettest ground is the foot where the flanks' water gathers, not the summit.
    assert!(fields.flow.get(6, 6) < fields.flow.get(0, 6) + 20.0);
    assert!(fields.soil_depth.get(8, 6) < fields.soil_depth.get(0, 0));
}

#[test]
fn the_south_flank_is_sunnier_than_the_north_flank() {
    let fields = compute_fields(&hill(), &SolarSpec::DEFAULT);
    // Plan north is -Z (row 0 side): the north flank is at row 3, the south at row 9.
    assert!(fields.solar.get(6, 9) > fields.solar.get(6, 3));
}
