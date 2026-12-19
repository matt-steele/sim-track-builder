//! Unit tests for the parent module.
use super::*;
use crate::layout::Station;
use crate::pit::test_support::{ids, stadium};

#[test]
fn trims_move_one_edge_and_leave_the_centreline_alone() {
    let mut layout = stadium();
    let before = layout.clone();
    let trims = [EdgeTrim::new(Side::Left, Station::new("e1", 0.5), 1.5)];
    apply_edge_trims(&mut layout, &ids(), &trims);
    let at = layout.element_starts[0] + layout.element_length_m(0) * 0.5;
    let s = layout.track_at(at);
    assert!((s.trim_left - 1.5).abs() < 0.05, "{}", s.trim_left);
    assert_eq!(s.trim_right, 0.0);
    // The frame carries the trimmed width; nothing else about the samples moved.
    let frame = s.frame();
    assert!((frame.half_width_left - (s.half_width + s.trim_left)).abs() < 1e-9);
    assert_eq!(frame.half_width_right, s.half_width);
    for (a, b) in layout.samples.iter().zip(&before.samples) {
        assert_eq!((a.pose, a.s, a.half_width), (b.pose, b.s, b.half_width));
    }
}

#[test]
fn no_trims_clear_old_ones_and_unknown_elements_are_skipped() {
    let mut layout = stadium();
    let trims = [
        EdgeTrim::new(Side::Right, Station::new("e1", 0.5), -1.0),
        EdgeTrim::new(Side::Right, Station::new("zz", 0.5), -1.0),
    ];
    apply_edge_trims(&mut layout, &ids(), &trims);
    assert!(layout.samples.iter().any(|s| s.trim_right < 0.0));
    apply_edge_trims(&mut layout, &ids(), &[]);
    assert!(
        layout
            .samples
            .iter()
            .all(|s| s.trim_right == 0.0 && s.trim_left == 0.0)
    );
}

#[test]
fn an_edge_never_comes_closer_than_half_the_least_width() {
    let mut layout = stadium();
    let narrow = layout.samples[0].half_width;
    let trims = [EdgeTrim::new(Side::Left, Station::new("e1", 0.5), -3.0)];
    apply_edge_trims(&mut layout, &ids(), &trims);
    for s in &layout.samples {
        assert!(s.half_width + s.trim_left >= MIN_WIDTH_M / 2.0 - 1e-9);
    }
    assert!(narrow > 0.0);
}

#[test]
fn the_exported_centreline_carries_the_trims() {
    let mut layout = stadium();
    let plain = layout.centreline().unwrap();
    let trims = [EdgeTrim::new(Side::Right, Station::new("e1", 0.5), 2.0)];
    apply_edge_trims(&mut layout, &ids(), &trims);
    let trimmed = layout.centreline().unwrap();
    let wider = |a: &[crate::track::Frame], b: &[crate::track::Frame]| {
        a.iter()
            .zip(b)
            .filter(|(x, y)| x.half_width_right > y.half_width_right + 1.0)
            .count()
    };
    assert!(wider(trimmed.frames(), plain.frames()) > 0);
    assert!(
        trimmed
            .frames()
            .iter()
            .zip(plain.frames())
            .all(|(t, p)| { t.position == p.position && t.half_width_left == p.half_width_left })
    );
}

#[test]
fn walls_and_the_map_edge_follow_the_trimmed_edge() {
    use crate::wall::{Wall, WallKind, wall_fit, wall_sections};
    let mut layout = stadium();
    let wall = Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.2),
        Station::new("e1", 0.8),
    );
    let sections = |layout: &crate::layout::Layout| {
        let fit = wall_fit(&wall, &ids(), layout).unwrap();
        wall_sections(&wall, &fit, layout, &|_| 0.0, &|_| 0.0)
    };
    let before = sections(&layout)[10].near;
    let trims = [EdgeTrim::new(Side::Left, Station::new("e1", 0.5), 2.0)];
    apply_edge_trims(&mut layout, &ids(), &trims);
    let after = sections(&layout);
    // Somewhere along the wall it now stands up to 2 m further out; none stands closer.
    let moved = after
        .iter()
        .map(|s| (s.near - before).length())
        .fold(0.0, f64::max);
    assert!(moved > 1.0, "{moved}");
    let s = layout.track_at(layout.element_starts[0] + layout.element_length_m(0) * 0.5);
    assert!((s.edge_m(Side::Left) - (s.half_width + 2.0)).abs() < 0.05);
    assert_eq!(s.edge_m(Side::Right), s.half_width);
}
