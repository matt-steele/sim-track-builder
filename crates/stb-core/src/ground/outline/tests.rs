//! Unit tests for the parent module.
use super::*;
use crate::ground::{BoundaryPoint, MIN_SPAN_M, RoadRef, SurfaceKind};
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::{ROAD_WIDTH_M, ids, stadium};
use crate::surface::{FlatSurface, LapRange, Section, SurfaceEdit};

/// A road banked the same everywhere: left edge `left_m`, right edge 0.
struct Banked {
    /// Left edge height, metres.
    left_m: f64,
}

impl RoadSurface for Banked {
    fn section(&self, _s: f64) -> Section {
        Section {
            left_m: self.left_m,
            right_m: 0.0,
        }
    }
    fn section_slope(&self, _s: f64) -> Section {
        Section::default()
    }
    fn dirty_range(&self, _edit: SurfaceEdit) -> LapRange {
        LapRange::Whole
    }
}

/// A point on `element`, `fraction` along it, `offset_m` out.
fn point(element: &str, fraction: f64, offset_m: f64) -> BoundaryPoint {
    BoundaryPoint {
        at: Station::new(element, fraction),
        offset_m,
        height_offset_m: 0.0,
    }
}

/// A gravel trap on the outside (right) of the first hairpin.
fn trap() -> RunoffArea {
    RunoffArea {
        id: "a1".to_owned(),
        name: "Gravel trap".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e2", 0.1),
        end: Station::new("e2", 0.9),
        points: vec![point("e2", 0.3, 20.0), point("e2", 0.7, 20.0)],
    }
}

#[test]
fn the_seam_follows_the_road_edge_and_meets_the_boundary() {
    let layout = stadium();
    let out = outline(&trap(), &ids(), &layout, &FlatSurface).unwrap();
    // Every seam vertex sits on the right edge, half the road's width out.
    for v in &out.seam {
        let (_, offset) = layout.position_of(v.x, v.y, None);
        assert!(
            (offset + ROAD_WIDTH_M / 2.0).abs() < 0.02,
            "offset {offset}"
        );
    }
    // The boundary starts and ends on the seam's ends.
    assert_eq!(out.outer[0], out.seam[0]);
    let (a, b) = (out.outer.last().unwrap(), out.seam.last().unwrap());
    assert!((a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9);
    assert_eq!(out.ring().len(), out.outer.len() + out.seam.len() - 2);
    assert!(out.outer.iter().all(|v| v.height_m == 0.0));
    assert_eq!(
        (out.id.as_str(), out.surface, out.layer),
        ("a1", SurfaceKind::Gravel, 1)
    );
}

#[test]
fn default_heights_carry_the_banking_outward() {
    // Left edge 1 m up over a 12 m road: the slope rises 1/12 per metre to the left.
    let layout = stadium();
    let road = Banked { left_m: 1.0 };
    let mut left = trap();
    left.side = Side::Left;
    left.points = vec![point("e1", 0.5, 12.0)];
    (left.start, left.end) = (Station::new("e1", 0.3), Station::new("e1", 0.7));
    let out = outline(&left, &ids(), &layout, &road).unwrap();
    let top = out
        .outer
        .iter()
        .map(|v| v.height_m)
        .fold(f64::MIN, f64::max);
    assert!((top - 2.0).abs() < 1e-9, "left peak {top}");
    assert!((out.seam[0].height_m - 1.0).abs() < 1e-12);
    // On the right the same slope falls away, and the point's own offset adds on.
    let mut right = left.clone();
    right.side = Side::Right;
    right.points[0].height_offset_m = 0.5;
    let out = outline(&right, &ids(), &layout, &road).unwrap();
    let low = out
        .outer
        .iter()
        .map(|v| v.height_m)
        .fold(f64::MAX, f64::min);
    assert!((low - (-1.0 + 0.5)).abs() < 1e-9, "right low {low}");
}

#[test]
fn heights_between_knots_never_overshoot() {
    // Raise one point; nothing on the boundary goes above it or below the road.
    let mut area = trap();
    area.points[0].height_offset_m = 3.0;
    let out = outline(&area, &ids(), &stadium(), &FlatSurface).unwrap();
    assert!(
        out.outer
            .iter()
            .all(|v| (0.0..=3.0 + 1e-9).contains(&v.height_m))
    );
}

#[test]
fn an_area_may_run_through_the_start_line() {
    // From near the end of the lap to just past the start.
    let layout = stadium();
    let mut area = trap();
    (area.start, area.end) = (Station::new("e4", 0.95), Station::new("e1", 0.05));
    area.points = vec![point("e1", 0.0, 10.0)];
    let out = outline(&area, &ids(), &layout, &FlatSurface).unwrap();
    let along = (out.seam.len() - 1) as f64 * BOUNDARY_STEP_M;
    assert!(along > 20.0 && along < 60.0, "seam {along} m");
}

#[test]
fn anchors_must_make_a_real_stretch() {
    let layout = stadium();
    let mut same = trap();
    same.end = same.start.clone();
    assert_eq!(
        outline(&same, &ids(), &layout, &FlatSurface),
        Err(AreaError::TooShort)
    );
    // On an open section the end must come after the start.
    let mut open = layout.clone();
    open.closed = false;
    let mut backwards = trap();
    (backwards.start, backwards.end) = (backwards.end.clone(), backwards.start.clone());
    assert_eq!(
        outline(&backwards, &ids(), &open, &FlatSurface),
        Err(AreaError::TooShort)
    );
    assert!(outline(&trap(), &ids(), &open, &FlatSurface).is_ok());
    const { assert!(MIN_SPAN_GAP >= MIN_SPAN_M) };
}

#[test]
fn missing_elements_and_bad_points_are_named() {
    let layout = stadium();
    let mut gone = trap();
    gone.points[1].at.element = "e9".to_owned();
    assert_eq!(
        outline(&gone, &ids(), &layout, &FlatSurface),
        Err(AreaError::UnknownElement("e9".to_owned()))
    );
    let mut close = trap();
    close.points[1] = close.points[0].clone();
    assert_eq!(
        outline(&close, &ids(), &layout, &FlatSurface),
        Err(AreaError::PointsTooClose)
    );
    let mut empty = trap();
    empty.points.clear();
    assert_eq!(
        outline(&empty, &ids(), &layout, &FlatSurface),
        Err(AreaError::PointCount)
    );
}

#[test]
fn a_boundary_over_the_road_or_across_itself_is_refused() {
    let layout = stadium();
    // From the outside of the first straight to the outside of the far straight: over the road.
    let mut over = trap();
    (over.start, over.end) = (Station::new("e1", 0.4), Station::new("e1", 0.6));
    over.points = vec![point("e3", 0.5, 5.0)];
    assert_eq!(
        outline(&over, &ids(), &layout, &FlatSurface),
        Err(AreaError::CrossesRoad)
    );
    // Points that double back make the boundary cross itself.
    let mut tangled = trap();
    (tangled.start, tangled.end) = (Station::new("e1", 0.2), Station::new("e1", 0.4));
    tangled.points = vec![point("e1", 0.6, 10.0), point("e1", 0.1, 10.0)];
    assert_eq!(
        outline(&tangled, &ids(), &layout, &FlatSurface),
        Err(AreaError::SelfIntersects)
    );
}

#[test]
fn outlines_resolves_each_area_on_its_own() {
    let mut bad = trap();
    bad.points.clear();
    let all = outlines(&[trap(), bad], &ids(), &stadium(), &FlatSurface);
    assert!(all[0].is_ok());
    assert_eq!(all[1], Err(AreaError::PointCount));
}

#[test]
fn wrapping_helpers() {
    // The end is moved within one lap ahead of the start.
    let mut to = 5.0;
    from_lap(&mut to, 90.0, 100.0);
    assert_eq!(to, 105.0);
    let mut to = 90.0;
    from_lap(&mut to, 90.0, 100.0);
    assert_eq!(to, 190.0);
    let v = GroundVertex {
        x: 1.0,
        y: 2.0,
        height_m: 3.0,
    };
    assert_eq!(v.plan(), (1.0, 2.0));
}

#[test]
fn default_heights_start_from_a_profiled_edge() {
    // A 2% crown everywhere: the seam sits 12 cm down at the edge and the ground keeps falling outward.
    use crate::surface::{
        CrossProfile, ElevationBaseline, Ends, Pivot, ProfileAnchor, ProfileBlend, ProfileCurve,
        ProfilePreset, ProfiledSurface,
    };
    let layout = stadium();
    let lap = Ends::Periodic {
        period: layout.length_m,
    };
    let crown = ProfileCurve::new(&ProfilePreset::Crowned.points(), Pivot::Centre)
        .unwrap()
        .columns();
    let blend = ProfileBlend::new(
        &[ProfileAnchor {
            s: 0.0,
            profile: crown,
        }],
        CrossProfile::FLAT,
        lap,
    )
    .unwrap();
    let road = ProfiledSurface::new(ElevationBaseline::new(&[], lap).unwrap(), blend);
    let mut left = trap();
    left.side = Side::Left;
    left.points = vec![point("e1", 0.5, 12.0)];
    (left.start, left.end) = (Station::new("e1", 0.3), Station::new("e1", 0.7));
    let out = outline(&left, &ids(), &layout, &road).unwrap();
    let edge = -0.02 * ROAD_WIDTH_M / 2.0;
    assert!(
        (out.seam[0].height_m - edge).abs() < 1e-9,
        "{}",
        out.seam[0].height_m
    );
    let low = out
        .outer
        .iter()
        .map(|v| v.height_m)
        .fold(f64::MAX, f64::min);
    assert!(low < edge, "outer {low}");
}
