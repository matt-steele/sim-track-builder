//! Tests for the gap fill inside the blend: the ground between two nearby seams is
//! graded straight across instead of dipping towards the natural ground.
use super::*;

/// 2 m shoulder, 20 m blend widening to 100 m at a 0.6 grade, and gaps up to `gap_fill_m` filled.
fn spec(gap_fill_m: f64) -> BlendSpec {
    BlendSpec {
        shoulder_m: 2.0,
        blend_m: 20.0,
        max_blend_m: DEFAULT_MAX_BLEND_M,
        max_slope: DEFAULT_MAX_SLOPE,
        gap_fill_m,
    }
}

/// The height (natural ground 0 m) at `y` between a straight seam along y = 0 at
/// `low` m and one along y = `gap` at `high` m, both cut into 4 m segments.
fn across(spec: &BlendSpec, y: f64, gap: f64, (low, high): (f64, f64)) -> f64 {
    let mut acc = BlendAccumulator::default();
    let mut x = -200.0;
    while x < 200.0 {
        // The segment's closest point to the point (at x = 0) is x = 0 clamped to it.
        let along = 0.0_f64.clamp(x, x + 4.0);
        for (seam_y, height_m) in [(0.0, low), (gap, high)] {
            let (dx, dy) = (along, seam_y - y);
            let distance_m = dx.hypot(dy);
            let toward = (dx / distance_m, dy / distance_m);
            let hit = SeamHit {
                distance_m,
                height_m,
                toward,
                length_m: 4.0,
                facing: toward.1.abs(),
                shape: None,
                slope: 0.0,
            };
            acc.add(spec, &hit, 0.0);
        }
        x += 4.0;
    }
    acc.height(spec, 0.0)
}

#[test]
fn a_narrow_gap_between_raised_roads_no_longer_dips() {
    // Two roads 8 m up, 40 m apart, as at a hairpin: without the fill the middle sank
    // most of the way to the natural ground; with it the ground stays at road height.
    let at = |s: &BlendSpec| across(s, 20.0, 40.0, (8.0, 8.0));
    assert!(at(&spec(0.0)) < 6.0, "{}", at(&spec(0.0)));
    assert!((at(&spec(60.0)) - 8.0).abs() < 0.01, "{}", at(&spec(60.0)));
}

#[test]
fn a_gap_between_roads_at_different_heights_grades_evenly() {
    // 6 m and 12 m up, 40 m apart: the ground climbs from one to the other, never dipping.
    let s = spec(60.0);
    let mut previous = across(&s, 0.5, 40.0, (6.0, 12.0));
    let mut y = 1.0;
    while y < 40.0 {
        let now = across(&s, y, 40.0, (6.0, 12.0));
        assert!(
            now >= previous - 1e-9 && (6.0..=12.0).contains(&now),
            "{y}: {now}"
        );
        previous = now;
        y += 0.5;
    }
    assert!((across(&s, 20.0, 40.0, (6.0, 12.0)) - 9.0).abs() < 0.01);
}

#[test]
fn a_wide_gap_keeps_each_roads_own_blend() {
    // 100 m apart is past the fill width and its fade: the middle is as with no fill.
    let off = across(&spec(0.0), 50.0, 100.0, (8.0, 8.0));
    let on = across(&spec(60.0), 50.0, 100.0, (8.0, 8.0));
    assert!((on - off).abs() < 1e-9, "{on} vs {off}");
}

#[test]
fn beside_a_single_road_the_gap_fill_changes_nothing() {
    // Only one seam: nothing lies on the other side.
    let single = |s: &BlendSpec, y: f64| {
        let mut acc = BlendAccumulator::default();
        let mut x = -200.0;
        while x < 200.0 {
            let along = 0.0_f64.clamp(x, x + 4.0);
            let distance_m = along.hypot(y);
            let toward = (along / distance_m, -y / distance_m);
            let hit = SeamHit {
                distance_m,
                height_m: 8.0,
                toward,
                length_m: 4.0,
                facing: toward.1.abs(),
                shape: None,
                slope: 0.0,
            };
            acc.add(s, &hit, 0.0);
            x += 4.0;
        }
        acc.height(s, 0.0)
    };
    for y in [1.0, 5.0, 12.0, 25.0, 40.0] {
        assert!(
            (single(&spec(60.0), y) - single(&spec(0.0), y)).abs() < 1e-9,
            "{y}"
        );
    }
}

#[test]
fn the_gap_fill_widens_the_reach_and_must_be_bounded() {
    // Reach covers the fill width and its fade; the fill must be finite, 0 to the limit.
    assert_eq!(spec(0.0).reach_for((0.0, 0.0), (0.0, 0.0)), 22.0);
    assert_eq!(spec(50.0).reach_for((0.0, 0.0), (0.0, 0.0)), 75.0);
    assert_eq!(spec(200.0).reach_m(), 300.0);
    assert!(spec(0.0).is_valid() && spec(MAX_BLEND_LIMIT_M).is_valid());
    for bad in [-1.0, f64::NAN, MAX_BLEND_LIMIT_M + 1.0] {
        assert!(!spec(bad).is_valid(), "{bad}");
    }
    assert_eq!(spec(1e6).capped().gap_fill_m, MAX_BLEND_LIMIT_M);
}
