//! Unit tests for the parent module.
use super::*;

#[test]
fn tie_point_and_scale_give_the_corner_and_steps() {
    // Tie raster (2, 3) to map (1000, 5000) with 10 m pixels.
    let t = [2.0, 3.0, 0.0, 1000.0, 5000.0, 0.0];
    let g = Georef::from_tags(Some(&t), Some(&[10.0, 10.0, 0.0]), None, false).unwrap();
    assert_eq!((g.x0, g.y0, g.dx, g.dy), (980.0, 5030.0, 10.0, -10.0));
    assert_eq!(g.value_offset, 0.5);
    // The centre of pixel (0, 0) is value (0, 0).
    assert_eq!(g.value_index(985.0, 5025.0), (0.0, 0.0));
    let p = Georef::from_tags(Some(&t), Some(&[10.0, 10.0, 0.0]), None, true).unwrap();
    assert_eq!(p.value_index(1000.0, 5000.0), (2.0, 3.0));
}

#[test]
fn a_matrix_is_read_when_there_is_no_tie_point() {
    let m = [
        2.0, 0.0, 0.0, 100.0, 0.0, -3.0, 0.0, 200.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let g = Georef::from_tags(None, None, Some(&m), true).unwrap();
    assert_eq!((g.x0, g.y0, g.dx, g.dy), (100.0, 200.0, 2.0, -3.0));
    let mut turned = m;
    turned[1] = 0.5;
    assert_eq!(
        Georef::from_tags(None, None, Some(&turned), true),
        Err(DemError::Rotated)
    );
    let mut perspective = m;
    perspective[12] = 1e-3;
    assert_eq!(
        Georef::from_tags(None, None, Some(&perspective), true),
        Err(DemError::Rotated)
    );
}

#[test]
fn control_points_and_negative_scales_are_refused() {
    // Two tie points: a set of control points for a warp.
    let two = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 9.0, 9.0, 0.0, 2.0, 0.0, 0.0];
    assert_eq!(
        Georef::from_tags(Some(&two), Some(&[1.0, 1.0]), None, false),
        Err(DemError::Rotated)
    );
    let t = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0];
    for scale in [[1.0, -1.0], [-1.0, 1.0]] {
        assert_eq!(
            Georef::from_tags(Some(&t), Some(&scale), None, false),
            Err(DemError::NoGeoreference)
        );
    }
}

#[test]
fn missing_or_broken_georeferencing_is_refused() {
    assert_eq!(
        Georef::from_tags(None, None, None, false),
        Err(DemError::NoGeoreference)
    );
    let t = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0];
    assert_eq!(
        Georef::from_tags(Some(&t), Some(&[0.0, 1.0]), None, false),
        Err(DemError::NoGeoreference)
    );
    assert_eq!(
        Georef::from_tags(Some(&t), Some(&[f64::NAN, 1.0]), None, false),
        Err(DemError::NoGeoreference)
    );
    assert_eq!(
        Georef::from_tags(Some(&t[..3]), Some(&[1.0, 1.0]), None, false),
        Err(DemError::NoGeoreference)
    );
}
