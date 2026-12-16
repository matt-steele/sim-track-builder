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
            height_m: 5.0,
            toward: (0.0, -1.0),
            length_m: 10.0,
            facing: 1.0,
            shape: None,
            slope: 0.0,
        }
    );
    let past = closest_on(&seg, (14.0, 3.0));
    assert_eq!(
        past,
        NearestSeam {
            distance_m: 5.0,
            height_m: 10.0,
            toward: (-0.8, -0.6),
            length_m: 10.0,
            facing: 0.6,
            shape: None,
            slope: 0.0,
        }
    );
    // A segment of zero length is its first end.
    let dot = closest_on(&[v(1.0, 1.0, 2.0), v(1.0, 1.0, 2.0)], (4.0, 5.0));
    assert_eq!(
        dot,
        NearestSeam {
            distance_m: 5.0,
            height_m: 2.0,
            toward: (-0.6, -0.8),
            length_m: 0.0,
            facing: 1.0,
            shape: None,
            slope: 0.0,
        }
    );
}

#[test]
fn near_lists_every_segment_within_reach() {
    // Two parallel seams: both are listed near the middle, one at the edge, none far off.
    let index = SeamIndex::new(
        vec![
            [v(0.0, 0.0, 1.0), v(100.0, 0.0, 1.0)],
            [v(0.0, 10.0, 3.0), v(100.0, 10.0, 3.0)],
        ],
        20.0,
        |_| 20.0,
    );
    let mut heights: Vec<f64> = index.near((50.0, 2.0)).map(|n| n.height_m).collect();
    heights.sort_by(f64::total_cmp);
    assert_eq!(heights, vec![1.0, 3.0]);
    // Past the first seam's reach only the second is listed.
    let far: Vec<_> = index.near((50.0, 29.5)).collect();
    assert_eq!(far.len(), 1);
    assert_eq!(far[0].height_m, 3.0);
    assert_eq!(index.near((50.0, 31.0)).count(), 0);
    assert_eq!(index.near((5_000.0, 5_000.0)).count(), 0);
}

#[test]
fn conform_holds_the_shoulder_then_eases_to_the_natural_height() {
    // One seam at 4 m, natural ground at 0 m, 2 m shoulder, 20 m blend.
    let spec = BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: 20.0,
        max_slope: 0.6,
        gap_fill_m: 0.0,
    };
    let index = SeamIndex::new(
        vec![[v(0.0, 0.0, 4.0), v(100.0, 0.0, 4.0)]],
        spec.reach_m(),
        |_| spec.reach_m(),
    );
    let at = |d: f64| conform(&index, (50.0, d), 0.0, &spec);
    assert_eq!(at(0.0), 4.0);
    assert_eq!(at(2.0), 4.0);
    assert!((at(12.0) - 2.0).abs() < 1e-9);
    assert_eq!(at(22.0), 0.0);
    // With no seam in reach the natural height is kept.
    assert_eq!(conform(&index, (50.0, 40.0), 4.0, &spec), 4.0);
}

#[test]
fn conform_is_continuous_between_seams_at_different_heights() {
    // Two parallel roads 40 m apart, 10 m and 30 m up: the land between has no step.
    let spec = BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: 100.0,
        max_slope: 0.6,
        gap_fill_m: 0.0,
    };
    let index = SeamIndex::new(
        vec![
            [v(0.0, 0.0, 10.0), v(100.0, 0.0, 10.0)],
            [v(0.0, 40.0, 30.0), v(100.0, 40.0, 30.0)],
        ],
        spec.reach_m(),
        |_| spec.reach_m(),
    );
    let mut previous = conform(&index, (50.0, 0.0), 0.0, &spec);
    let mut y = 0.1;
    while y <= 40.0 {
        let now = conform(&index, (50.0, y), 0.0, &spec);
        assert!((now - previous).abs() < 0.3, "step at {y}");
        previous = now;
        y += 0.1;
    }
}

#[test]
fn each_segment_reaches_only_as_far_as_its_own_reach() {
    // A short-reach seam and a long-reach one 100 m apart: 30 m from each, only the
    // long one is found; the cell size does not widen the short one.
    let index = SeamIndex::new(
        vec![
            [v(0.0, 0.0, 1.0), v(100.0, 0.0, 1.0)],
            [v(0.0, 100.0, 30.0), v(100.0, 100.0, 30.0)],
        ],
        20.0,
        |[a, _]| if a.height_m > 10.0 { 60.0 } else { 20.0 },
    );
    let found: Vec<f64> = index.near((50.0, 70.0)).map(|n| n.height_m).collect();
    assert_eq!(found, vec![30.0]);
    assert_eq!(index.near((50.0, 30.0)).count(), 0);
}

#[test]
fn hit_passes_every_field_to_the_blend() {
    // The blend sees the same distance, height, direction, length and facing.
    let seam = NearestSeam {
        distance_m: 3.0,
        height_m: 5.0,
        toward: (0.6, -0.8),
        length_m: 10.0,
        facing: 0.9,
        shape: None,
        slope: 0.0,
    };
    let hit = seam.hit();
    assert_eq!(
        (
            hit.distance_m,
            hit.height_m,
            hit.toward,
            hit.length_m,
            hit.facing
        ),
        (3.0, 5.0, (0.6, -0.8), 10.0, 0.9)
    );
}

#[test]
fn segments_report_their_own_shape_and_reach() {
    // Two parallel seams, one shaped to reach 5 m and one plain reaching 50 m.
    let shape = SeamShape {
        hold_m: 2.0,
        falloff_m: 3.0,
    };
    let a = [v(0.0, 0.0, 1.0), v(10.0, 0.0, 1.0)];
    let b = [v(0.0, 30.0, 1.0), v(10.0, 30.0, 1.0)];
    let index = SeamIndex::with_shapes(
        vec![a, b],
        20.0,
        |segment| (segment[0].y == 0.0).then_some((shape, 0.0)),
        |_, shape| shape.map_or(50.0, |s| s.reach_m()),
    );
    // At y = 4 the shaped seam is 4 m away (within its 5 m reach) and the plain one 26 m.
    let seams: Vec<NearestSeam> = index.near((5.0, 4.0)).collect();
    assert_eq!(seams.len(), 2);
    assert_eq!(seams[0].shape, Some(shape));
    assert_eq!(seams[1].shape, None);
    // At y = 8 the shaped seam is out of its reach.
    assert_eq!(
        index.near((5.0, 8.0)).filter(|s| s.shape.is_some()).count(),
        0
    );
    assert_eq!(seams[0].hit().shape, Some(shape));
}
