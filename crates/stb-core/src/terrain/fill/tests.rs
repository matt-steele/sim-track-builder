//! Unit tests for the parent module.
use super::*;

/// A seam `distance_m` away towards `toward`, 4 m long.
fn hit(distance_m: f64, toward: (f64, f64)) -> SeamHit {
    SeamHit {
        distance_m,
        height_m: 0.0,
        toward,
        length_m: 4.0,
        facing: 1.0,
        shape: None,
        slope: 0.0,
    }
}

/// The gap fill at a point `y` metres north of a straight seam at `y = 0` (offset
/// `low`) and south of one at `y = gap` (offset `high`), both sampled every 4 m from
/// x = -200 to 200 m, with a fill width of `width_m`.
fn between(y: f64, gap: f64, (low, high): (f64, f64), width_m: f64) -> GapFill {
    let mut fill = GapFill::default();
    let mut x = -200.0;
    while x < 200.0 {
        // The segment's closest point to the point (at x = 0) is x = 0 clamped to it.
        let along = 0.0_f64.clamp(x, x + 4.0);
        for (seam_y, offset) in [(0.0, low), (gap, high)] {
            let (dx, dy) = (along, seam_y - y);
            let distance = dx.hypot(dy);
            if distance > 0.0 {
                let toward = (dx / distance, dy / distance);
                let seam = SeamHit {
                    facing: facing((4.0, 0.0), toward),
                    shape: None,
                    ..hit(distance, toward)
                };
                fill.add(width_m, &seam, offset);
            }
        }
        x += 4.0;
    }
    fill
}

#[test]
fn the_diamond_angle_runs_round_the_turn_continuously() {
    // The axes are whole numbers, opposites are 2 apart, and it rises with the angle.
    assert_eq!(diamond_angle((1.0, 0.0)), 0.0);
    assert_eq!(diamond_angle((0.0, 1.0)), 1.0);
    assert_eq!(diamond_angle((-1.0, 0.0)), 2.0);
    assert_eq!(diamond_angle((0.0, -1.0)), 3.0);
    let d = diamond_angle((0.6, 0.8));
    assert!((diamond_angle((-0.6, -0.8)) - d - 2.0).abs() < 1e-12);
    let mut previous = -1.0;
    for step in 0..360 {
        let a = f64::from(step).to_radians();
        let now = diamond_angle((a.cos(), a.sin()));
        assert!(now > previous && now < TURN, "{step}");
        previous = now;
    }
    // A zero vector has no direction; it maps to 0 rather than a NaN.
    assert_eq!(diamond_angle((0.0, 0.0)), 0.0);
}

#[test]
fn the_cone_is_full_near_a_direction_and_empty_far_from_it() {
    assert_eq!(cone(0.0), 1.0);
    assert_eq!(cone(-FULL_ANGLE), 1.0);
    assert_eq!(cone(CONE_ANGLE), 0.0);
    let mid = cone(f64::midpoint(FULL_ANGLE, CONE_ANGLE));
    assert!((mid - 0.5).abs() < 1e-12);
}

#[test]
fn a_seam_marks_its_nearest_directions() {
    // A seam due east, 10 m away: the east direction (0) holds 10 m, the opposite none.
    let mut fill = GapFill::default();
    fill.mark_directions(&hit(10.0, (1.0, 0.0)));
    assert_eq!(fill.reach[0], 10.0);
    assert!(fill.reach[DIRECTIONS / 2].is_infinite());
    // A nearer seam replaces it; a farther one does not.
    fill.mark_directions(&hit(6.0, (1.0, 0.0)));
    fill.mark_directions(&hit(20.0, (1.0, 0.0)));
    assert_eq!(fill.reach[0], 6.0);
    // Just off the direction, within the full angle, it still counts at its distance.
    let mut skew = GapFill::default();
    let a = 0.2_f64;
    skew.mark_directions(&hit(10.0, (a.cos(), a.sin())));
    assert_eq!(skew.reach[0], 10.0);
}

#[test]
fn seams_on_one_side_make_no_gap_and_opposite_seams_do() {
    let mut fill = GapFill::default();
    assert!(fill.gap_m().is_infinite());
    fill.add(60.0, &hit(10.0, (0.0, 1.0)), 5.0);
    fill.add(60.0, &hit(14.0, (0.0, 1.0)), 5.0);
    assert!(fill.gap_m().is_infinite());
    assert_eq!(fill.share(60.0), 0.0);
    fill.add(60.0, &hit(20.0, (0.0, -1.0)), 1.0);
    assert_eq!(fill.gap_m(), 30.0);
    assert_eq!(fill.share(60.0), 1.0);
}

#[test]
fn the_share_fades_out_past_the_fill_width() {
    let gap = |g: f64| {
        let mut fill = GapFill::default();
        fill.add(40.0, &hit(g / 2.0, (1.0, 0.0)), 0.0);
        fill.add(40.0, &hit(g / 2.0, (-1.0, 0.0)), 0.0);
        fill.share(40.0)
    };
    assert_eq!(gap(40.0), 1.0);
    assert!((gap(50.0) - 0.5).abs() < 1e-12);
    assert_eq!(gap(60.0), 0.0);
    // A zero width, or no seams, gives no share.
    assert_eq!(GapFill::default().share(40.0), 0.0);
    let mut fill = GapFill::default();
    fill.add(0.0, &hit(5.0, (1.0, 0.0)), 1.0);
    assert_eq!(fill, GapFill::default());
}

#[test]
fn seams_beyond_the_fill_reach_are_ignored() {
    let mut fill = GapFill::default();
    fill.add(40.0, &hit(40.0 * (1.0 + FADE_SHARE), (1.0, 0.0)), 3.0);
    assert_eq!(fill, GapFill::default());
    fill.add(40.0, &hit(30.0, (1.0, 0.0)), 3.0);
    assert!(fill.weight > 0.0 && fill.nearest_m == 30.0);
}

#[test]
fn across_a_gap_the_grade_rises_evenly_with_no_dip() {
    // Seams 40 m apart at offsets 2 m and 10 m: in the middle the grade is the mean, a
    // quarter of the way it is near a quarter of the rise, and it only ever climbs.
    let at = |y: f64| between(y, 40.0, (2.0, 10.0), 60.0).offset(2.0);
    assert!((at(20.0) - 6.0).abs() < 0.01, "{}", at(20.0));
    assert!((at(10.0) - 4.0).abs() < 1.0, "{}", at(10.0));
    assert!((at(30.0) - 8.0).abs() < 1.0, "{}", at(30.0));
    let mut previous = at(0.5);
    let mut y = 1.0;
    while y < 40.0 {
        let now = at(y);
        assert!(
            now >= previous - 1e-9 && (2.0..=10.0).contains(&now),
            "at {y}: {now}"
        );
        previous = now;
        y += 0.5;
    }
    // Within the shoulder the nearest seam holds.
    assert!((at(1.0) - 2.0).abs() < 0.05, "{}", at(1.0));
    assert!(between(20.0, 40.0, (2.0, 10.0), 60.0).share(60.0) > 0.999);
}

#[test]
fn facing_is_one_square_on_and_zero_end_on() {
    assert!((facing((4.0, 0.0), (0.0, -1.0)) - 1.0).abs() < 1e-12);
    assert!(facing((4.0, 0.0), (1.0, 0.0)).abs() < 1e-12);
    assert!((facing((0.0, 2.0), (0.6, 0.8)) - 0.6).abs() < 1e-12);
    assert_eq!(facing((0.0, 0.0), (1.0, 0.0)), 1.0);
}

#[test]
fn an_end_on_seam_marks_no_direction() {
    // Far along a straight road, its parts lie east and west of the point but end-on.
    let mut fill = GapFill::default();
    let end_on = SeamHit {
        facing: 0.3,
        shape: None,
        ..hit(12.0, (1.0, 0.0))
    };
    fill.mark_directions(&end_on);
    fill.mark_directions(&SeamHit {
        toward: (-1.0, 0.0),
        shape: None,
        ..end_on
    });
    assert!(fill.gap_m().is_infinite());
}
