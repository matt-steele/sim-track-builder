//! Unit tests for the parent module.
use super::*;
use stb_core::kerb::{DEFAULT_WIDTH_M, MAX_HEIGHT_M};

use crate::session::tests::stadium as stadium_session;

/// A map point at `out_m` metres left of the stadium's first straight, `along_m` along it.
fn beside_first_straight(session: &Session, along_m: f64, out_m: f64) -> [f64; 2] {
    let layout = session.editor().layout();
    let sample = layout.track_at(along_m);
    let (x, y) = offset_point(&sample.pose, out_m);
    let at = to_map(x, y);
    [f64::from(at[0]), f64::from(at[1])]
}

#[test]
fn default_kerbs_are_listed_with_their_outlines() {
    let mut session = stadium_session();
    let count = session.place_default_kerbs().unwrap();
    let views = session.kerb_views();
    assert_eq!(views.len(), count);
    assert!(count > 0);
    let first = &views[0];
    assert_eq!(first.number, 1);
    // The first stadium corner is the second element.
    assert_eq!(first.element, 2);
    assert_eq!(first.profile, "rounded");
    assert_eq!(first.width_m, DEFAULT_WIDTH_M);
    assert_eq!(first.inner.len(), first.outer.len());
    assert!(first.inner.len() as f64 >= first.length_m / OUTLINE_STEP_M);
    // The ends taper: inner and outer meet there; mid-way they are a kerb's width apart,
    // the inner line on the road edge and the outer one past it.
    let gap = |i: usize| {
        let (a, b) = (first.inner[i], first.outer[i]);
        f64::from((a[0] - b[0]).hypot(a[1] - b[1]))
    };
    assert!(gap(0) < 1e-3);
    assert!((gap(first.inner.len() / 2) - DEFAULT_WIDTH_M).abs() < 1e-3);
}

#[test]
fn kerbs_are_added_picked_and_edited() {
    let mut session = stadium_session();
    // Half a metre out past the left edge, where a kerb lies.
    let half = session.editor().layout().track_at(100.0).half_width;
    let on_left = beside_first_straight(&session, 100.0, half + 0.5);
    let id = session.add_kerb_at(on_left).unwrap();
    let view = &session.kerb_views()[0];
    assert_eq!(view.side, "left");
    assert!((view.length_m - 2.0 * NEW_KERB_HALF_M).abs() < 1e-6);
    // Picked on its strip, not on the road a metre in, far out, or on the right.
    assert_eq!(session.kerb_at(on_left, 0.0), Some(id.clone()));
    let on_road = beside_first_straight(&session, 100.0, half - 1.0);
    assert_eq!(session.kerb_at(on_road, 0.5), None);
    let far_out = beside_first_straight(&session, 100.0, half + DEFAULT_WIDTH_M + 1.0);
    assert_eq!(session.kerb_at(far_out, 0.5), None);
    let right = beside_first_straight(&session, 100.0, -(half + 0.5));
    assert_eq!(session.kerb_at(right, 0.5), None);
    // Edits.
    session.set_kerb_width(&id, 2.0).unwrap();
    session.set_kerb_height(&id, MAX_HEIGHT_M).unwrap();
    session.set_kerb_profile(&id, "ramp").unwrap();
    session.set_kerb_side(&id, "right").unwrap();
    let view = &session.kerb_views()[0];
    assert_eq!((view.side, view.profile), ("right", "ramp"));
    assert_eq!((view.width_m, view.height_m), (2.0, MAX_HEIGHT_M));
    assert_eq!(session.kerb_at(right, 0.5), Some(id.clone()));
    // Bad names and values are refused with a reason.
    assert!(session.set_kerb_profile(&id, "square").is_err());
    assert!(session.set_kerb_side(&id, "middle").is_err());
    assert!(session.set_kerb_width(&id, 99.0).is_err());
    assert!(session.set_kerb_height("k99", 0.1).is_err());
    session.remove_kerb(&id).unwrap();
    assert!(session.kerb_views().is_empty());
    assert!(session.remove_kerb(&id).is_err());
}

#[test]
fn dragging_an_end_slides_it_along_its_edge() {
    let mut session = stadium_session();
    let half = session.editor().layout().track_at(100.0).half_width;
    let id = session
        .add_kerb_at(beside_first_straight(&session, 100.0, half))
        .unwrap();
    // Drag the end 30 m further along (and well off the road: it stays on the edge).
    let to = beside_first_straight(&session, 140.0, half + 20.0);
    session.move_kerb_end(&id, false, to).unwrap();
    let view = &session.kerb_views()[0];
    assert!(
        (view.length_m - (140.0 - 90.0)).abs() < 0.5,
        "{}",
        view.length_m
    );
    let back = beside_first_straight(&session, 95.0, half);
    session.move_kerb_end(&id, true, back).unwrap();
    assert!((session.kerb_views()[0].length_m - 45.0).abs() < 0.5);
    assert!(session.move_kerb_end("k99", true, back).is_err());
}

#[test]
fn names_round_trip() {
    assert_eq!(side_of(side_name(Side::Left)), Ok(Side::Left));
    assert_eq!(side_of(side_name(Side::Right)), Ok(Side::Right));
    assert_eq!(profile_of("flat"), Ok(KerbProfile::Flat));
    assert!(profile_of("x").is_err());
}

#[test]
fn a_kerb_that_does_not_fit_hides_the_list() {
    // An open section: a kerb that runs backwards cannot be placed, so nothing is listed.
    let mut session = stadium_session();
    session.set_closed(false).unwrap();
    let ids = session.editor().document().ids().to_vec();
    let layout = session.editor().layout().clone();
    let start = station(500.0, &ids, &layout).unwrap();
    let end = station(100.0, &ids, &layout).unwrap();
    let now = session.now();
    session
        .editor
        .add_kerb(Side::Left, (start, end), now)
        .unwrap();
    assert!(session.kerb_views().is_empty());
    assert_eq!(session.kerb_at([0.0, 0.0], 1.0), None);
    // Positions past an open section's ends are held to it.
    assert!(station(-10.0, &ids, &layout).is_ok());
    // Ids that do not match the layout's elements give no station.
    assert!(station(10.0, &[], &layout).is_err());
}

#[test]
fn where_kerbs_overlap_the_widest_is_picked() {
    // Two kerbs on the same stretch of the left edge: the wider one wins the pick.
    let mut session = stadium_session();
    let half = session.editor().layout().track_at(100.0).half_width;
    let on_left = beside_first_straight(&session, 100.0, half + 0.5);
    let narrow = session.add_kerb_at(on_left).unwrap();
    let wide = session.add_kerb_at(on_left).unwrap();
    session.set_kerb_width(&wide, 2.0).unwrap();
    assert_eq!(session.kerb_at(on_left, 0.5), Some(wide.clone()));
    // Make the other one narrower instead, and the default-width one wins.
    session.set_kerb_width(&wide, 0.5).unwrap();
    assert_eq!(session.kerb_at(on_left, 0.5), Some(narrow));
}

#[test]
fn a_station_off_the_layout_has_no_element_number() {
    let ids = ["a".to_owned(), "b".to_owned()];
    assert_eq!(element_number(&Station::new("b", 0.5), &ids), 2);
    assert_eq!(element_number(&Station::new("zz", 0.5), &ids), 0);
}

#[test]
fn profile_ribs_and_colours_are_listed_and_edited() {
    let mut session = stadium_session();
    session.place_default_kerbs().unwrap();
    let id = session.kerb_views()[0].id.clone();
    // Shown as the preset's points, no ribs, and the default colours.
    let view = &session.kerb_views()[0];
    assert!(!view.points.is_empty());
    assert_eq!(view.ribs, None);
    assert_eq!(view.colours.len(), 2);
    assert_eq!(view.band_m, 1.0);
    // Points arrive in any order and make the profile custom.
    session
        .set_kerb_points(&id, &[[0.7, 0.2], [0.3, 1.0]])
        .unwrap();
    let view = &session.kerb_views()[0];
    assert_eq!(view.profile, "custom");
    assert_eq!(view.points, vec![[0.3, 1.0], [0.7, 0.2]]);
    assert!(session.set_kerb_points(&id, &[[2.0, 0.5]]).is_err());
    session.set_kerb_ribs(&id, Some([0.02, 0.15, 0.4])).unwrap();
    assert_eq!(session.kerb_views()[0].ribs, Some([0.02, 0.15, 0.4]));
    assert!(session.set_kerb_ribs(&id, Some([9.0, 0.15, 0.4])).is_err());
    session.set_kerb_ribs(&id, None).unwrap();
    session
        .set_kerb_colours(&id, Some((vec![[1, 2, 3], [4, 5, 6], [7, 8, 9]], 0.5)))
        .unwrap();
    let view = &session.kerb_views()[0];
    assert_eq!((view.colours.len(), view.band_m), (3, 0.5));
    assert!(
        session
            .set_kerb_colours(&id, Some((vec![[0; 3]], 0.5)))
            .is_err()
    );
    session.set_kerb_colours(&id, None).unwrap();
    assert_eq!(session.kerb_views()[0].colours.len(), 2);
}
