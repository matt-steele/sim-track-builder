use super::*;

/// A pose at `(x, y)` heading `heading` radians.
fn pose(x: f64, y: f64, heading: f64) -> Pose {
    Pose { x, y, heading }
}

/// A blend point.
fn point(along: f64, offset_m: f64) -> BlendPoint {
    BlendPoint {
        id: "n1".to_owned(),
        along,
        offset_m,
    }
}

#[test]
fn units_and_directions() {
    assert_eq!(unit((3.0, 4.0), (1.0, 0.0)), (0.6, 0.8));
    assert_eq!(unit((0.0, 0.0), (0.0, 1.0)), (0.0, 1.0));
    let d = dir_of(std::f64::consts::FRAC_PI_2);
    assert!(d.0.abs() < 1e-12 && (d.1 - 1.0).abs() < 1e-12);
    assert_eq!(distance((0.0, 0.0), (3.0, 4.0)), 5.0);
}

#[test]
fn hermite_hits_its_ends_with_its_tangents() {
    let (p0, p1) = ((0.0, 0.0), (10.0, 5.0));
    let (m0, m1) = ((4.0, 0.0), (0.0, 4.0));
    let (start, slope0) = hermite(p0, m0, p1, m1, 0.0);
    let (end, slope1) = hermite(p0, m0, p1, m1, 1.0);
    assert_eq!((start, slope0), (p0, m0));
    assert!((end.0 - p1.0).abs() < 1e-12 && (end.1 - p1.1).abs() < 1e-12);
    assert!((slope1.0 - m1.0).abs() < 1e-12 && (slope1.1 - m1.1).abs() < 1e-12);
    // A span scales unit directions by its chord.
    let (_, s) = span(p0, (1.0, 0.0), p1, (0.0, 1.0), 0.0);
    assert!((s.0 - distance(p0, p1)).abs() < 1e-12);
}

#[test]
fn a_straight_blend_is_a_straight_line_of_even_points() {
    let points = blend_curve(pose(0.0, 0.0, 0.0), pose(10.0, 0.0, 0.0), &[]);
    assert_eq!(points.first(), Some(&(0.0, 0.0)));
    assert_eq!(points.last(), Some(&(10.0, 0.0)));
    assert_eq!(points.len(), 21);
    assert!(points.iter().all(|p| p.1.abs() < 1e-12));
    assert_eq!(min_radius_m(&points), f64::INFINITY);
}

#[test]
fn an_s_blend_keeps_both_headings() {
    let points = blend_curve(pose(0.0, 0.0, 0.0), pose(60.0, 15.0, 0.0), &[]);
    assert!(
        (points[1].1 - points[0].1).abs() < 0.05,
        "leaves heading east"
    );
    let count = points.len();
    assert!(
        (points[count - 1].1 - points[count - 2].1).abs() < 0.05,
        "arrives heading east"
    );
    assert!(min_radius_m(&points) > 20.0);
}

#[test]
fn a_blend_point_pushes_the_curve_through_it() {
    let (from, to) = (pose(0.0, 0.0, 0.0), pose(40.0, 0.0, 0.0));
    let target = pushed(from, to, &point(0.5, 5.0));
    assert!((target.0 - 20.0).abs() < 1e-9 && (target.1 - 5.0).abs() < 1e-9);
    let points = blend_curve(from, to, &[point(0.5, 5.0)]);
    assert!(
        points
            .iter()
            .any(|p| (p.0 - target.0).abs() < 1e-9 && (p.1 - target.1).abs() < 1e-9)
    );
    assert!(points.iter().all(|p| p.1 >= -1e-9), "bulges left only");
}

#[test]
fn blend_points_are_used_in_order_along_the_blend() {
    let (from, to) = (pose(0.0, 0.0, 0.0), pose(40.0, 0.0, 0.0));
    let late = BlendPoint {
        id: "n2".to_owned(),
        along: 0.75,
        offset_m: -4.0,
    };
    let points = blend_curve(from, to, &[late, point(0.25, 4.0)]);
    let first_peak = points.iter().position(|p| p.1 > 3.9).unwrap();
    let first_dip = points.iter().position(|p| p.1 < -3.9).unwrap();
    assert!(first_peak < first_dip);
}

#[test]
fn min_radius_reads_a_circle() {
    let circle: Vec<PlanPoint> = (0..20)
        .map(|k| {
            let a = f64::from(k) * 0.1;
            (25.0 * a.cos(), 25.0 * a.sin())
        })
        .collect();
    assert!((min_radius_m(&circle) - 25.0).abs() < 1e-6);
    assert_eq!(min_radius_m(&circle[..2]), f64::INFINITY);
}

#[test]
fn locate_inverts_pushed() {
    let (from, to) = (pose(0.0, 0.0, 0.0), pose(60.0, 15.0, 0.0));
    for (along, offset) in [(0.2, 3.0), (0.5, -6.0), (0.8, 0.0)] {
        let at = pushed(from, to, &point(along, offset));
        let (a, o) = locate_on_blend(from, to, at);
        assert!((a - along).abs() < 1e-3, "{a} vs {along}");
        assert!((o - offset).abs() < 1e-2, "{o} vs {offset}");
    }
    // Points past the ends clamp to them.
    let (a, _) = locate_on_blend(from, to, (-20.0, 0.0));
    assert_eq!(a, 0.0);
    // A blend with no length still answers.
    let same = pose(1.0, 1.0, 0.0);
    assert_eq!(locate_on_blend(same, same, (1.0, 2.0)), (0.0, 1.0));
}
