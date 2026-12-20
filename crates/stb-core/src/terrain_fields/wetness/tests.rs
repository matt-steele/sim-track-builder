//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A 2 x 1 grid holding `a` and `b`.
fn pair(a: f32, b: f32) -> Field {
    let spec = GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 2.0,
        cols: 2,
        rows: 1,
    };
    Field::new(spec, vec![a, b])
}

#[test]
fn gradient_of_floors_level_ground() {
    assert_eq!(gradient_of(0.0), MIN_SLOPE_GRADIENT);
    assert!((gradient_of(45.0) - 1.0).abs() < 1e-6);
}

#[test]
fn catchment_is_cells_times_spacing() {
    assert_eq!(catchment(10.0, 2.0), 20.0);
}

#[test]
fn combine_applies_the_function_per_node() {
    let out = combine(&pair(1.0, 2.0), &pair(10.0, 20.0), |s, a| f64::from(s + a));
    assert_eq!(out.values(), &[11.0, 22.0]);
}

#[test]
fn wetness_is_higher_with_more_water_and_less_slope() {
    // Nodes: (45 deg, 1 cell) and (5 deg, 100 cells).
    let twi = wetness_index(&pair(45.0, 5.0), &pair(1.0, 100.0), 2.0);
    // First: ln(2 / 1); second: ln(200 / tan 5 deg).
    assert!((twi.get(0, 0) - 2.0_f32.ln()).abs() < 1e-5);
    assert!(twi.get(1, 0) > twi.get(0, 0) + 5.0);
}

#[test]
fn erosion_grows_with_water_and_slope() {
    let e = erosion_index(&pair(5.0, 30.0), &pair(1.0, 100.0), 2.0);
    assert!(e.get(1, 0) > e.get(0, 0));
    // No water and no slope: ln(1 + 0.002) is close to nothing.
    let none = erosion_index(&pair(0.0, 0.0), &pair(1.0, 1.0), 2.0);
    assert!(none.get(0, 0) < 0.01);
}

#[test]
fn soil_is_deepest_on_wet_flats_and_thinnest_on_steep_ground() {
    // Flat and very wet, steep and very wet, flat and dry.
    let spec = *pair(0.0, 0.0).spec();
    let slope = Field::new(GridSpec { cols: 3, ..spec }, vec![0.0, 60.0, 0.0]);
    let twi = Field::new(GridSpec { cols: 3, ..spec }, vec![20.0, 20.0, 0.0]);
    let soil = soil_depth(&slope, &twi);
    assert!((f64::from(soil.get(0, 0)) - MAX_SOIL_DEPTH_M).abs() < 1e-5);
    assert!((f64::from(soil.get(1, 0)) - MIN_SOIL_DEPTH_M).abs() < 1e-5);
    let dry = MIN_SOIL_DEPTH_M + (MAX_SOIL_DEPTH_M - MIN_SOIL_DEPTH_M) * DRY_SOIL_SHARE;
    assert!((f64::from(soil.get(2, 0)) - dry).abs() < 1e-5);
}
