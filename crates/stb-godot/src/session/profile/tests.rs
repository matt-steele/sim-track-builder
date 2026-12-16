//! Unit tests for the parent module.
use super::super::tests::stadium;
use super::*;

/// The map position on the stadium's centreline `d` metres along the lap.
pub(crate) fn on_track(d: f64) -> [f64; 2] {
    let pose = stadium().editor().layout().track_at(d).pose;
    let [x, y] = to_map(pose.x, pose.y);
    [f64::from(x), f64::from(y)]
}

/// The map position `d` metres along the first straight.
fn on_straight(d: f64) -> [f64; 2] {
    on_track(d)
}

#[test]
fn slices_are_added_on_the_road_numbered_and_drawn_across_it() {
    // Two slices out of order: numbered in lap order, bars spanning the road.
    let mut s = stadium();
    let late = s.add_profile_slice_at(on_straight(200.0)).unwrap();
    let early = s.add_profile_slice_at(on_straight(50.0)).unwrap();
    let views = s.profile_slices();
    assert_eq!((views[0].id.as_str(), views[0].number), (early.as_str(), 1));
    assert_eq!((views[1].id.as_str(), views[1].number), (late.as_str(), 2));
    let v = &views[0];
    let width = (v.left[0] - v.right[0]).hypot(v.left[1] - v.right[1]);
    let half = s.editor().layout().track_at(v.s).half_width;
    assert!((f64::from(width) - 2.0 * half).abs() < 1e-3);
    assert_eq!((v.preset, v.pivot, v.element), ("flat", "centre", 0));
    // Off the road is refused.
    assert!(s.add_profile_slice_at([50.0, 500.0]).is_err());
}

#[test]
fn slices_are_picked_by_their_bar_moved_and_removed() {
    // A press on the bar picks it; elsewhere picks nothing.
    let mut s = stadium();
    let id = s.add_profile_slice_at(on_straight(100.0)).unwrap();
    assert_eq!(
        s.profile_slice_at(on_straight(100.5), 2.0),
        Some(id.clone())
    );
    assert_eq!(
        s.profile_slice_at(on_straight(100.0), 0.5),
        Some(id.clone())
    );
    assert_eq!(s.profile_slice_at(on_straight(150.0), 2.0), None);
    // With two bars in reach, the nearer one wins.
    let near = s.add_profile_slice_at(on_straight(104.0)).unwrap();
    assert_eq!(
        s.profile_slice_at(on_straight(103.0), 5.0),
        Some(near.clone())
    );
    s.remove_profile_slice(&near).unwrap();
    s.move_profile_slice_to(&id, on_straight(120.0)).unwrap();
    assert!((s.profile_slices()[0].s - 120.0).abs() < 1.0);
    assert!(s.move_profile_slice_to(&id, [0.0, 900.0]).is_err());
    s.remove_profile_slice(&id).unwrap();
    assert!(s.profile_slices().is_empty());
    assert!(s.remove_profile_slice(&id).is_err());
}

#[test]
fn the_fall_follows_the_blended_profile() {
    // Flat everywhere by default; a camber-right default falls right all round.
    let mut s = stadium();
    assert!(s.profile_fall(10).iter().all(|f| f.fall == 0.0));
    s.set_default_profile("camberRight").unwrap();
    let fall = s.profile_fall(1);
    assert_eq!(fall.len(), 2);
    assert!(fall.iter().all(|f| (f.fall - 0.04).abs() < 1e-9));
}

#[test]
fn helpers_name_pivots_and_measure_segments() {
    // Pivot names match the save's names; distances clamp to the segment's ends.
    use stb_core::surface::Pivot;
    for p in [Pivot::Centre, Pivot::LeftEdge, Pivot::RightEdge] {
        assert_eq!(serde_json::to_value(p).unwrap(), pivot_name(p));
    }
    assert!((segment_distance([0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]) - 1.0).abs() < 1e-12);
    assert!((segment_distance([3.0, 0.0], [-1.0, 0.0], [1.0, 0.0]) - 2.0).abs() < 1e-12);
    assert!((segment_distance([0.0, 2.0], [0.0, 0.0], [0.0, 0.0]) - 2.0).abs() < 1e-12);
}

#[test]
fn a_click_near_the_road_lands_within_the_grace_and_misses_beyond_it() {
    // Just past the edge: refused with the default grace, accepted with a wider one.
    let mut s = stadium();
    let at = on_track(100.0);
    let half = s.editor().layout().track_at(100.0).half_width;
    // Step sideways (map y is the lap's lateral axis on the first straight).
    let off = [at[0], at[1] + half + 4.0];
    assert!(s.add_profile_slice_at(off).is_err());
    assert!(s.add_profile_slice_near(off, 8.0).is_ok());
    assert!(s.add_profile_slice_near([50.0, 500.0], 8.0).is_err());
}

#[test]
fn slices_slide_to_a_distance_and_refuse_bad_ones() {
    // The slider's distance wraps onto the lap; a crowded or non-finite one is refused.
    let mut s = stadium();
    let id = s.add_profile_slice_at(on_track(100.0)).unwrap();
    s.add_profile_slice_at(on_track(300.0)).unwrap();
    s.move_profile_slice_to_s(&id, 150.0).unwrap();
    assert!((s.profile_slices()[0].s - 150.0).abs() < 1.0);
    assert!(s.move_profile_slice_to_s(&id, 300.2).is_err());
    assert!(s.move_profile_slice_to_s(&id, f64::NAN).is_err());
    assert!(s.move_profile_slice_to_s("v9", 10.0).is_err());
}

#[test]
fn a_slice_is_duplicated_ahead_with_its_cross_section() {
    // The copy sits the asked distance on and shares the shape; bad asks are refused.
    let mut s = stadium();
    let id = s.add_profile_slice_at(on_track(100.0)).unwrap();
    s.set_profile_preset(&id, "crowned").unwrap();
    let copy = s.duplicate_profile_slice_ahead(&id, 60.0).unwrap();
    let views = s.profile_slices();
    assert_ne!(copy, id);
    assert!((views[1].s - views[0].s - 60.0).abs() < 1.0);
    assert_eq!((views[0].preset, views[1].preset), ("crowned", "crowned"));
    assert!(s.duplicate_profile_slice_ahead(&id, 0.2).is_err());
    assert!(s.duplicate_profile_slice_ahead(&id, f64::NAN).is_err());
    assert!(s.duplicate_profile_slice_ahead("v9", 10.0).is_err());
}
