//! Unit tests for the parent module.
use super::*;

/// A ground vertex at plan (`x`, `y`) with `height_m`.
fn v(x: f64, y: f64, height_m: f64) -> GroundVertex {
    GroundVertex { x, y, height_m }
}

#[test]
fn closest_point_clamps_to_the_segment_and_mixes_heights() {
    let seg = [v(0.0, 0.0, 0.0), v(10.0, 0.0, 10.0)];
    let mid = closest_on(&seg, (5.0, 3.0));
    assert_eq!(
        mid,
        NearestSeam {
            distance_m: 3.0,
            height_m: 5.0
        }
    );
    let past = closest_on(&seg, (14.0, 3.0));
    assert_eq!(
        past,
        NearestSeam {
            distance_m: 5.0,
            height_m: 10.0
        }
    );
    // A segment of zero length is its first end.
    let dot = closest_on(&[v(1.0, 1.0, 2.0), v(1.0, 1.0, 2.0)], (4.0, 5.0));
    assert_eq!(
        dot,
        NearestSeam {
            distance_m: 5.0,
            height_m: 2.0
        }
    );
}

#[test]
fn nearest_finds_the_closest_seam_within_reach() {
    // Two parallel seams; the nearer wins, and nothing past the reach is found.
    let index = SeamIndex::new(
        vec![
            [v(0.0, 0.0, 1.0), v(100.0, 0.0, 1.0)],
            [v(0.0, 10.0, 3.0), v(100.0, 10.0, 3.0)],
        ],
        20.0,
    );
    let near_low = index.nearest((50.0, 2.0)).unwrap();
    assert_eq!(near_low.height_m, 1.0);
    assert!((near_low.distance_m - 2.0).abs() < 1e-12);
    assert_eq!(index.nearest((50.0, 9.0)).unwrap().height_m, 3.0);
    // Just inside the reach, and beyond it (or in a cell no segment reaches).
    assert!(index.nearest((50.0, 29.5)).is_some());
    assert!(index.nearest((50.0, 31.0)).is_none());
    assert!(index.nearest((5_000.0, 5_000.0)).is_none());
}

#[test]
fn conform_holds_the_shoulder_then_eases_to_the_natural_height() {
    // Seam at 10 m, natural ground at 0 m, 2 m shoulder, 20 m blend.
    let at = |d: f64| {
        conform(
            0.0,
            Some(NearestSeam {
                distance_m: d,
                height_m: 10.0,
            }),
            2.0,
            20.0,
        )
    };
    assert_eq!(at(0.0), 10.0);
    assert_eq!(at(2.0), 10.0);
    assert!((at(12.0) - 5.0).abs() < 1e-12);
    assert_eq!(at(22.0), 0.0);
    assert_eq!(at(40.0), 0.0);
    // With no seam in reach the natural height is kept.
    assert_eq!(conform(4.0, None, 2.0, 20.0), 4.0);
    // A zero blend steps at the shoulder.
    let step = |d: f64| {
        conform(
            0.0,
            Some(NearestSeam {
                distance_m: d,
                height_m: 10.0,
            }),
            2.0,
            0.0,
        )
    };
    assert_eq!(step(1.0), 10.0);
    assert_eq!(step(3.0), 0.0);
}
