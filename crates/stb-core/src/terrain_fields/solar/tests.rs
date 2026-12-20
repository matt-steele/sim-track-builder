//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A 7 x 7 grid at 1 m spacing, heights from `f(x, z)`.
fn ground(f: impl Fn(f64, f64) -> f64) -> Heightfield {
    let spec = GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 1.0,
        cols: 7,
        rows: 7,
    };
    let mut hf = Heightfield::flat(spec, 0.0).unwrap();
    for row in 0..7 {
        for col in 0..7 {
            hf.set_height(col, row, f(col as f64, row as f64));
        }
    }
    hf
}

#[test]
fn sun_vectors_are_unit_length_and_above_the_horizon() {
    let vectors = SolarSpec::DEFAULT.sun_vectors();
    assert!(!vectors.is_empty());
    for v in vectors {
        assert!((v[0] * v[0] + v[1] * v[1] + v[2] * v[2] - 1.0).abs() < 1e-9);
        assert!(v[2] > 0.0);
    }
}

#[test]
fn the_sun_stands_south_at_noon_in_the_northern_summer() {
    let spec = SolarSpec {
        latitude_deg: 40.0,
        day_of_year: 172,
        samples: 49,
    };
    // The middle sample is solar noon: no east part, a southward (negative north) part.
    let noon = spec
        .sun_vectors()
        .into_iter()
        .max_by(|a, b| a[2].total_cmp(&b[2]))
        .unwrap();
    assert!(noon[0].abs() < 1e-9);
    assert!(noon[1] < 0.0);
    // Elevation at the solstice is 90 - latitude + tilt.
    assert!((noon[2].asin().to_degrees() - (90.0 - 40.0 + AXIAL_TILT_DEG)).abs() < 0.5);
}

#[test]
fn polar_night_has_no_sun_and_zero_load() {
    let spec = SolarSpec {
        latitude_deg: 89.0,
        day_of_year: 355,
        samples: 24,
    };
    assert!(spec.sun_vectors().is_empty());
    assert_eq!(solar_load(&ground(|_, _| 0.0), &spec).get(3, 3), 0.0);
}

#[test]
fn default_is_the_default_constant() {
    assert_eq!(SolarSpec::default(), SolarSpec::DEFAULT);
}

#[test]
fn level_ground_gets_exactly_one() {
    let load = solar_load(&ground(|_, _| 3.0), &SolarSpec::DEFAULT);
    assert!((load.get(3, 3) - 1.0).abs() < 1e-6);
}

#[test]
fn south_slopes_get_more_sun_than_north_slopes_in_the_northern_hemisphere() {
    // Plan north is -Z. Height falls toward +Z (south): it faces south.
    let facing_south = solar_load(&ground(|_, z| -0.5 * z), &SolarSpec::DEFAULT);
    let facing_north = solar_load(&ground(|_, z| 0.5 * z), &SolarSpec::DEFAULT);
    assert!(facing_south.get(3, 3) > 1.0);
    assert!(facing_north.get(3, 3) < 1.0);
}

#[test]
fn east_and_west_slopes_get_the_same_over_a_whole_day() {
    let east = solar_load(&ground(|x, _| -0.5 * x), &SolarSpec::DEFAULT);
    let west = solar_load(&ground(|x, _| 0.5 * x), &SolarSpec::DEFAULT);
    assert!((east.get(3, 3) - west.get(3, 3)).abs() < 1e-5);
}

#[test]
fn daily_sun_never_counts_a_surface_facing_away() {
    // A wall facing straight down gets nothing from a sun overhead.
    assert_eq!(daily_sun((0.0, 0.0), &[[0.0, 0.0, -1.0]]), 0.0);
    assert!((daily_sun((0.0, 0.0), &[[0.0, 0.0, 1.0]]) - 1.0).abs() < 1e-12);
}
