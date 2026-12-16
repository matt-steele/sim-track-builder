//! Unit tests for the parent module.
use super::*;

/// A session holding one curve drawn east from map (0, 0) through (50, 0) to (100, 0);
/// returns it and the curve's id.
fn drawn() -> (Session, String) {
    let mut session = Session::default();
    let id = session.add_land_curve_at([0.0, 0.0]).unwrap();
    session
        .insert_land_curve_point(&id, 1, [50.0, 0.0])
        .unwrap();
    session
        .insert_land_curve_point(&id, 2, [100.0, 0.0])
        .unwrap();
    (session, id)
}

#[test]
fn plan_and_map_positions_swap_the_sign_of_north() {
    // Map Y is world Z, which points south.
    assert_eq!(plan([3.0, 4.0]), (3.0, -4.0));
    assert_eq!(to_map((3.0, -4.0)), [3.0, 4.0]);
}

#[test]
fn a_curve_is_drawn_listed_and_lined() {
    // Three points, each new one at its neighbour's height, and a line through them.
    let (session, id) = drawn();
    let views = session.land_curves();
    assert_eq!(views.len(), 1);
    let v = &views[0];
    assert_eq!((v.id.as_str(), v.number), (id.as_str(), 1));
    assert_eq!(v.points, vec![[0.0, 0.0], [50.0, 0.0], [100.0, 0.0]]);
    assert_eq!(v.heights, vec![NEW_POINT_HEIGHT_M; 3]);
    assert_eq!(
        (v.top_width_m, v.falloff_m),
        (DEFAULT_TOP_WIDTH_M, DEFAULT_CURVE_FALLOFF_M)
    );
    assert_eq!(v.line.first(), Some(&[0.0, 0.0]));
    assert_eq!(v.line.last(), Some(&[100.0, 0.0]));
    assert!(v.line.len() > 40);
}

#[test]
fn points_and_lines_are_picked_by_nearness() {
    // A point within reach; between points, the line and the index a new point takes.
    let (session, id) = drawn();
    assert_eq!(
        session.land_curve_point_at([49.0, 1.0], 3.0),
        Some((id.clone(), 1))
    );
    assert_eq!(session.land_curve_point_at([25.0, 0.0], 3.0), None);
    assert_eq!(
        session.land_curve_line_at([25.0, 1.0], 3.0),
        Some((id.clone(), 1))
    );
    assert_eq!(
        session.land_curve_line_at([75.0, -1.0], 3.0),
        Some((id.clone(), 2))
    );
    assert_eq!(session.land_curve_line_at([25.0, 30.0], 3.0), None);
}

#[test]
fn lines_are_kept_while_a_curves_points_stay_the_same() {
    // Two views in a row make the line once; a new width keeps it; a move remakes it.
    let (mut session, id) = drawn();
    let first = session.land_curves();
    let changes = session.curve_lines.changes();
    assert_eq!(session.land_curves(), first);
    assert_eq!(session.curve_lines.changes(), changes);
    session.set_land_curve_shape(&id, 9.0, 50.0).unwrap();
    let _ = session.land_curves();
    assert_eq!(session.curve_lines.changes(), changes);
    session
        .move_land_curve_point(&id, 2, [100.0, 30.0])
        .unwrap();
    let _ = session.land_curves();
    assert!(session.curve_lines.changes() > changes);
}

#[test]
fn the_nearer_of_two_curves_wins_a_pick() {
    // A second curve 10 m north of the first: with both in reach, the nearer is picked.
    let (mut session, id) = drawn();
    let other = session.add_land_curve_at([0.0, -10.0]).unwrap();
    session
        .insert_land_curve_point(&other, 1, [100.0, -10.0])
        .unwrap();
    assert_eq!(
        session.land_curve_point_at([0.0, -8.0], 20.0),
        Some((other.clone(), 0))
    );
    assert_eq!(
        session.land_curve_point_at([0.0, -2.0], 20.0),
        Some((id.clone(), 0))
    );
    assert_eq!(
        session.land_curve_line_at([30.0, -7.0], 20.0),
        Some((other, 1))
    );
    assert_eq!(
        session.land_curve_line_at([30.0, -3.0], 20.0),
        Some((id, 1))
    );
}

#[test]
fn nearest_insert_never_puts_a_point_before_the_first() {
    // At the very start the new point still goes after point 0; a lone point takes 1.
    let (session, _) = drawn();
    let curve = &session.editor.document().terrain_curves()[0];
    let line = line_of(&curve.points);
    assert_eq!(nearest_insert(&line, 3, (0.0, 0.0), 1.0), Some((0.0, 1)));
    let single = line_of(&curve.points[..1]);
    assert_eq!(nearest_insert(&single, 1, (0.5, 0.0), 1.0), Some((0.5, 1)));
}

#[test]
fn inserting_between_points_takes_their_mean_height() {
    // Raise the ends, then insert between point 0 and 1 and at the end.
    let (mut session, id) = drawn();
    session.set_land_curve_height(&id, 0, 9.0).unwrap();
    session.set_land_curve_height(&id, 1, 3.0).unwrap();
    assert_eq!(session.insert_land_curve_point(&id, 1, [25.0, 10.0]), Ok(1));
    assert_eq!(session.land_curves()[0].heights[1], 6.0);
    session
        .insert_land_curve_point(&id, 4, [150.0, 0.0])
        .unwrap();
    assert_eq!(session.land_curves()[0].heights[4], NEW_POINT_HEIGHT_M);
    // An index past the end, even the largest, is refused without panicking.
    assert!(
        session
            .insert_land_curve_point(&id, 9, [0.0, 50.0])
            .is_err()
    );
    assert!(
        session
            .insert_land_curve_point(&id, usize::MAX, [0.0, 50.0])
            .is_err()
    );
    // An unknown curve is refused, with the reason.
    assert!(
        session
            .insert_land_curve_point("c9", 0, [0.0, 9.0])
            .unwrap_err()
            .contains("c9")
    );
}

#[test]
fn points_move_and_go_and_curves_reshape_and_go() {
    let (mut session, id) = drawn();
    session
        .move_land_curve_point(&id, 2, [100.0, 40.0])
        .unwrap();
    assert_eq!(session.land_curves()[0].points[2], [100.0, 40.0]);
    session.remove_land_curve_point(&id, 1).unwrap();
    assert_eq!(session.land_curves()[0].points.len(), 2);
    session.set_land_curve_shape(&id, 12.0, 70.0).unwrap();
    let v = &session.land_curves()[0];
    assert_eq!((v.top_width_m, v.falloff_m), (12.0, 70.0));
    assert!(
        session
            .set_land_curve_shape(&id, 12.0, 1.0)
            .unwrap_err()
            .contains("falloff")
    );
    session.remove_land_curve(&id).unwrap();
    assert!(session.land_curves().is_empty());
    assert!(session.remove_land_curve(&id).is_err());
}

#[test]
fn refused_edits_say_why() {
    let (mut session, id) = drawn();
    assert!(
        session
            .move_land_curve_point(&id, 1, [0.2, 0.0])
            .unwrap_err()
            .contains("apart")
    );
    assert!(
        session
            .set_land_curve_height(&id, 0, 1e9)
            .unwrap_err()
            .contains("height")
    );
    assert!(
        session
            .remove_land_curve_point(&id, 7)
            .unwrap_err()
            .contains('7')
    );
    assert!(
        session
            .add_land_curve_at([1e9, 0.0])
            .unwrap_err()
            .contains("origin")
    );
}
