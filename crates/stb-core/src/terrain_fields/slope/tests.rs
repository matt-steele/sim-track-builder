//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// A 9 x 9 grid at 2 m spacing, heights from `f(x, z)`.
fn ground(f: impl Fn(f64, f64) -> f64) -> Heightfield {
    let spec = GridSpec {
        origin_x: 0.0,
        origin_z: 0.0,
        spacing_m: 2.0,
        cols: 9,
        rows: 9,
    };
    let mut hf = Heightfield::flat(spec, 0.0).unwrap();
    for row in 0..9 {
        for col in 0..9 {
            hf.set_height(col, row, f(col as f64 * 2.0, row as f64 * 2.0));
        }
    }
    hf
}

#[test]
fn gradient_of_a_ramp_is_its_rise_per_metre_on_every_node() {
    // Rises 0.5 m per metre toward +X: also true on edge nodes.
    let hf = ground(|x, _| 0.5 * x);
    for (col, row) in [(4, 4), (0, 4), (8, 8), (4, 0)] {
        let (dx, dz) = gradient(&hf, col, row);
        assert!((dx - 0.5).abs() < 1e-5 && dz.abs() < 1e-5, "{col},{row}");
    }
}

#[test]
fn slope_of_a_45_degree_ramp_is_45_degrees() {
    let (slope, _) = slope_aspect(&ground(|x, _| x));
    assert!((slope.get(4, 4) - 45.0).abs() < 1e-3);
}

#[test]
fn level_ground_has_no_slope_and_no_aspect() {
    let (slope, aspect) = slope_aspect(&ground(|_, _| 7.0));
    assert_eq!(slope.get(3, 3), 0.0);
    assert_eq!(aspect.get(3, 3), FLAT_ASPECT_DEG);
}

#[test]
fn aspect_is_the_compass_bearing_of_the_downhill_side() {
    // Plan north is -Z, east is +X. Falling toward the east faces east (90).
    let (_, east) = slope_aspect(&ground(|x, _| -x));
    assert!((east.get(4, 4) - 90.0).abs() < 1e-3);
    // Height rising toward the south (+Z) falls to the north: it faces north (0).
    let (_, north) = slope_aspect(&ground(|_, z| z));
    assert!(north.get(4, 4).abs() < 1e-3);
    // Falling toward the south faces south (180); rising toward the east faces west (270).
    let (_, south) = slope_aspect(&ground(|_, z| -z));
    assert!((south.get(4, 4) - 180.0).abs() < 1e-3);
    let (_, west) = slope_aspect(&ground(|x, _| x));
    assert!((west.get(4, 4) - 270.0).abs() < 1e-3);
}

#[test]
fn bearing_wraps_into_0_to_360_and_marks_level_ground() {
    assert_eq!(bearing(0.0, 0.0), FLAT_ASPECT_DEG);
    assert!((bearing(0.5, 0.5) - 315.0).abs() < 1e-3);
}
