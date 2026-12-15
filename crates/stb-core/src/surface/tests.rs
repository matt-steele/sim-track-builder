//! Unit tests for the parent module.
use super::*;

/// Tolerance for exact-arithmetic results.
const EPS: f64 = 1e-12;

#[test]
fn level_sections_have_no_cross_slope() {
    // Both edges at one height: flat across, that height everywhere.
    let s = Section::level(4.0);
    assert_eq!(
        s,
        Section {
            left_m: 4.0,
            right_m: 4.0
        }
    );
    assert_eq!(s.cross_slope(5.0, 5.0), 0.0);
    assert_eq!(s.height_at(-3.0, 5.0, 5.0), 4.0);
}

#[test]
fn banked_sections_are_a_straight_line_between_the_edges() {
    // Left edge 1 m above the right over a 10 m road: 10% towards the left.
    let s = Section {
        left_m: 3.0,
        right_m: 2.0,
    };
    assert!((s.cross_slope(5.0, 5.0) - 0.1).abs() < EPS);
    assert!((s.height_at(5.0, 5.0, 5.0) - 3.0).abs() < EPS);
    assert!((s.height_at(-5.0, 5.0, 5.0) - 2.0).abs() < EPS);
    assert!((s.height_at(0.0, 5.0, 5.0) - 2.5).abs() < EPS);
    // Uneven widths: the line still joins the edges, so the centre is nearer the wider side's edge.
    assert!((s.height_at(0.0, 2.0, 8.0) - 2.8).abs() < EPS);
    // Past the edge the line carries on (the grass leans with the road).
    assert!((s.height_at(15.0, 5.0, 5.0) - 4.0).abs() < EPS);
}

#[test]
fn zero_width_roads_take_the_mean_height() {
    // With no width there is no slope; the height is the edges' mean.
    let s = Section {
        left_m: 3.0,
        right_m: 1.0,
    };
    assert_eq!(s.cross_slope(0.0, 0.0), 0.0);
    assert_eq!(s.height_at(0.0, 0.0, 0.0), 2.0);
}

#[test]
fn lap_ranges_contain_their_stretch() {
    // Empty holds nothing, whole holds everything, spans hold their ends.
    assert!(!LapRange::Empty.contains(1.0));
    assert!(LapRange::Whole.contains(1.0));
    let plain = LapRange::Span {
        from: 10.0,
        to: 20.0,
    };
    assert!(plain.contains(10.0) && plain.contains(20.0) && plain.contains(15.0));
    assert!(!plain.contains(9.0) && !plain.contains(21.0));
    // A span through the start line holds both ends of the lap.
    let wrapped = LapRange::Span {
        from: 90.0,
        to: 5.0,
    };
    assert!(wrapped.contains(95.0) && wrapped.contains(2.0));
    assert!(!wrapped.contains(50.0));
    // Open-section spans may run to infinity.
    let open = LapRange::Span {
        from: f64::NEG_INFINITY,
        to: 30.0,
    };
    assert!(open.contains(-1e9) && !open.contains(31.0));
}

#[test]
fn the_flat_surface_is_level_at_zero() {
    // Every query on the flat surface is zero, and edits change nothing.
    let flat = FlatSurface;
    assert_eq!(flat.section(123.0), Section::default());
    assert_eq!(flat.section_slope(5.0), Section::default());
    assert_eq!(flat.dirty_range(SurfaceEdit::Elevation(0)), LapRange::Empty);
}
