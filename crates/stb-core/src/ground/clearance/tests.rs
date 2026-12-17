//! Unit tests for the parent module.
use super::*;
use crate::ground::test_support::rectangle;
use crate::ground::{BoundaryPoint, RoadRef, RunoffArea, SurfaceKind, outline};
use crate::kerb::KerbBands;
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium};
use crate::surface::FlatSurface;

/// An area beside the first straight, `out_m` metres out at its middle.
fn beside(side: Side, out_m: f64, surface: SurfaceKind) -> AreaOutline {
    let area = RunoffArea {
        id: "a1".to_owned(),
        name: "Area".to_owned(),
        surface,
        layer: 0,
        road: RoadRef::Track,
        side,
        start: Station::new("e1", 0.25),
        end: Station::new("e1", 0.75),
        points: vec![BoundaryPoint {
            at: Station::new("e1", 0.5),
            offset_m: out_m,
            height_offset_m: 0.0,
        }],
    };
    outline(
        &area,
        &ids(),
        &stadium(),
        &FlatSurface,
        &KerbBands::default(),
    )
    .unwrap()
}

#[test]
fn no_clearance_is_zero_all_round() {
    let none = Clearance::none(10.4);
    assert_eq!(none.left.len(), 11);
    assert_eq!(none.at(true, 3.0), 0.0);
    assert_eq!(none.at(false, -1.0), 0.0);
    assert_eq!(Clearance::none(0.0).left.len(), 1);
}

#[test]
fn samples_wrap_round_the_lap() {
    let mut c = Clearance::none(10.0);
    c.left[9] = 2.0;
    c.right[0] = 3.0;
    assert_eq!(c.index(-1.0), 9);
    assert_eq!(c.index(10.2), 0);
    assert_eq!(c.at(true, 19.0), 2.0);
    assert_eq!(c.at(false, 0.4), 3.0);
    // Restarting the lap 9 m on moves sample 9 to the front.
    let moved = c.starting_at(9.0);
    assert_eq!(moved.left[0], 2.0);
    assert_eq!(moved.right[1], 3.0);
}

#[test]
fn raising_follows_a_line_and_keeps_the_highest() {
    let mut c = Clearance::none(10.0);
    c.raise(true, (2.0, 0.0), (6.0, 4.0));
    assert_eq!(&c.left[2..=6], &[0.0, 1.0, 2.0, 3.0, 4.0]);
    // Either order, and a lower line does not lower anything.
    c.raise(true, (6.0, 1.0), (2.0, 1.0));
    assert_eq!(&c.left[2..=6], &[1.0, 1.0, 2.0, 3.0, 4.0]);
    // A stretch through the start line wraps, and one sample long works.
    c.raise(false, (-1.0, 5.0), (1.0, 5.0));
    assert_eq!((c.right[9], c.right[0], c.right[1]), (5.0, 5.0, 5.0));
    c.raise(false, (4.0, 7.0), (4.0, 7.0));
    assert_eq!(c.right[4], 7.0);
}

#[test]
fn a_boundary_sample_counts_only_on_its_own_side() {
    // The first straight runs east along y = 0 with a 12 m road.
    let layout = stadium();
    let (s, out) = beyond(&layout, &KerbBands::default(), (50.0, -16.0), false).unwrap();
    assert!((s - 50.0).abs() < 0.5 && (out - 10.0).abs() < 1e-6);
    assert_eq!(
        beyond(&layout, &KerbBands::default(), (50.0, -16.0), true),
        None
    );
    assert_eq!(
        beyond(&layout, &KerbBands::default(), (50.0, -2.0), false)
            .unwrap()
            .1,
        0.0
    );
    // Past a 1.5 m kerb on the right, the same sample is 1.5 m less beyond.
    let kerbs = KerbBands {
        spans: vec![crate::kerb::KerbSpan {
            side: Side::Right,
            start_s: 20.0,
            length_m: 60.0,
            width_m: 1.5,
            height_m: 0.05,
            shape: crate::kerb::KerbProfile::Flat.shape(),
        }],
        lap_m: layout.length_m,
        closed: true,
    };
    let (_, past) = beyond(&layout, &kerbs, (50.0, -16.0), false).unwrap();
    assert!((past - 8.5).abs() < 1e-6);
}

#[test]
fn areas_clear_their_side_round_their_stretch() {
    let layout = stadium();
    let c = clearance(
        &[beside(Side::Right, 20.0, SurfaceKind::Gravel)],
        &layout,
        &KerbBands::default(),
    );
    let middle = STRAIGHT_M / 2.0;
    assert!(
        (c.at(false, middle) - 20.0).abs() < 0.5,
        "{}",
        c.at(false, middle)
    );
    assert_eq!(c.at(true, middle), 0.0);
    assert_eq!(c.at(false, STRAIGHT_M * 0.1), 0.0);
    // Grass areas count too, on their own side.
    let grass = clearance(
        &[beside(Side::Left, 8.0, SurfaceKind::Grass)],
        &layout,
        &KerbBands::default(),
    );
    assert!(grass.at(true, middle) > 7.0);
    assert_eq!(grass.at(false, middle), 0.0);
}

#[test]
fn a_stretch_through_the_start_line_is_cleared_both_sides_of_it() {
    // A rectangle across the start line, south of the first straight (its right side),
    // with its seam on the road edge at y = -6 and its far side at y = -15.
    let layout = stadium();
    let lap = layout.length_m;
    let area = rectangle(
        "a",
        (-10.0, -6.0, 10.0, -15.0),
        0,
        SurfaceKind::Sand,
        &|_, _| 0.0,
    );
    let c = clearance(&[area], &layout, &KerbBands::default());
    assert!(c.at(false, 0.0) > 8.0);
    assert!(c.at(false, lap - 5.0) > 8.0);
    assert!(c.at(false, 5.0) > 8.0);
}
