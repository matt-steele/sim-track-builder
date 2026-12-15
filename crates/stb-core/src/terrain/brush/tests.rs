//! Unit tests for the parent module.
use super::*;
use crate::terrain::GridSpec;

/// Tolerance for heights stored as `f32`.
const EPS: f64 = 1e-5;

/// A level 21 x 21 grid at 1 m spacing centred on the origin.
fn field() -> Heightfield {
    let spec = GridSpec {
        origin_x: -10.0,
        origin_z: -10.0,
        spacing_m: 1.0,
        cols: 21,
        rows: 21,
    };
    Heightfield::flat(spec, 0.0).unwrap()
}

/// A smooth brush of the given radius.
fn smooth(radius_m: f64) -> Brush {
    Brush {
        radius_m,
        falloff: Falloff::Smooth,
    }
}

#[test]
fn validate_wants_a_positive_finite_radius() {
    // Good, zero, negative and NaN radii.
    assert_eq!(smooth(2.0).validate(), Ok(()));
    for r in [0.0, -1.0, f64::NAN] {
        assert_eq!(smooth(r).validate(), Err(TerrainError::BadValue));
    }
}

#[test]
fn weights_fade_from_one_to_zero() {
    // Both falloffs: 1 at the centre, 0 at the radius and beyond.
    let lin = Brush {
        radius_m: 4.0,
        falloff: Falloff::Linear,
    };
    for b in [smooth(4.0), lin] {
        assert_eq!(b.weight(0.0), 1.0);
        assert_eq!(b.weight(4.0), 0.0);
        assert_eq!(b.weight(9.0), 0.0);
        assert!((b.weight(2.0) - 0.5).abs() < 1e-12);
    }
    // The smooth falloff keeps more strength near the centre than the cone.
    assert!(smooth(4.0).weight(1.0) > lin.weight(1.0));
}

#[test]
fn raise_lifts_the_centre_fully_and_fades_out() {
    // A 3 m brush raising the centre node by 2 m.
    let mut hf = field();
    raise(&mut hf, (10, 10), 2.0, &smooth(3.0)).unwrap();
    assert!((hf.height(10, 10) - 2.0).abs() < EPS);
    // One node away it is partly raised; at the radius and beyond it is not.
    let near = hf.height(11, 10);
    assert!(near > 0.0 && near < 2.0);
    assert_eq!(hf.height(13, 10), 0.0);
    assert_eq!(hf.height(10, 14), 0.0);
    // Round, not square: the diagonal at the same grid reach is lower.
    assert!(hf.height(12, 12) < hf.height(12, 10));
}

#[test]
fn raise_hangs_over_the_edge_and_lowers() {
    // A brush on the corner node only touches nodes that exist; a negative delta digs.
    let mut hf = field();
    raise(&mut hf, (0, 0), -1.5, &smooth(5.0)).unwrap();
    assert!((hf.height(0, 0) + 1.5).abs() < EPS);
    assert!(hf.height(1, 1) < 0.0);
    assert_eq!(hf.height(20, 20), 0.0);
}

#[test]
fn raise_refuses_bad_input() {
    // A bad brush or a delta that is not finite changes nothing.
    let mut hf = field();
    assert_eq!(
        raise(&mut hf, (5, 5), 1.0, &smooth(0.0)),
        Err(TerrainError::BadValue)
    );
    assert_eq!(
        raise(&mut hf, (5, 5), f64::INFINITY, &smooth(2.0)),
        Err(TerrainError::BadValue)
    );
    assert_eq!(hf, field());
}

#[test]
fn raise_to_lands_exactly_and_reports_the_change() {
    // Dragging the handle up to 4 m, then back down to 1 m.
    let mut hf = field();
    let up = raise_to(&mut hf, (10, 10), 4.0, &smooth(3.0)).unwrap();
    assert!((up - 4.0).abs() < EPS);
    assert!((hf.height(10, 10) - 4.0).abs() < EPS);
    let down = raise_to(&mut hf, (10, 10), 1.0, &smooth(3.0)).unwrap();
    assert!((down + 3.0).abs() < EPS);
    assert!((hf.height(10, 10) - 1.0).abs() < EPS);
    // A target that is not finite is refused.
    assert_eq!(
        raise_to(&mut hf, (10, 10), f64::NAN, &smooth(3.0)),
        Err(TerrainError::BadValue)
    );
}
