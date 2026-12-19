//! Unit tests for the parent module.
use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ids, stadium_spec};

/// A document holding the stadium.
fn doc() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// A 20 m line east.
fn line() -> Vec<MapPoint> {
    vec![MapPoint::new(0.0, 0.0), MapPoint::new(20.0, 0.0)]
}

/// A document with one armco wall on [`line`].
fn with_wall() -> (Document, String) {
    let mut d = doc();
    let id = d.add_free_wall(WallKind::Armco, line()).unwrap();
    (d, id)
}

#[test]
fn walls_save_and_read_back_and_an_empty_list_writes_nothing() {
    let (d, _) = with_wall();
    let text = d.to_file_text("free", "2026-12-19T00:00:00Z");
    assert_eq!(open_file(&text).unwrap().free_walls(), d.free_walls());
    let plain = doc().to_file_text("plain", "2026-12-19T00:00:00Z");
    assert!(!plain.contains(FREE_WALL_FIELD));
}

#[test]
fn a_bad_saved_list_stays_an_extra_and_is_written_back() {
    let mut extras = Map::new();
    // Duplicate ids, a bad line, then not a list at all.
    let wall = json!({"id":"f1","kind":"armco","heightM":1.0,"points":[{"x":0.0,"z":0.0},{"x":9.0,"z":0.0}]});
    extras.insert(FREE_WALL_FIELD.to_owned(), json!([wall, wall]));
    assert!(take_free_walls(&mut extras).is_empty());
    extras.insert(
        FREE_WALL_FIELD.to_owned(),
        json!([{"id":"f1","kind":"armco","heightM":1.0,"points":[]}]),
    );
    assert!(take_free_walls(&mut extras).is_empty());
    extras.insert(FREE_WALL_FIELD.to_owned(), json!("nope"));
    assert!(take_free_walls(&mut extras).is_empty());
    assert!(extras.contains_key(FREE_WALL_FIELD));
    // A good list is taken out of the extras.
    extras.insert(FREE_WALL_FIELD.to_owned(), json!([wall]));
    assert_eq!(take_free_walls(&mut extras).len(), 1);
    assert!(!extras.contains_key(FREE_WALL_FIELD));
    // No field, nothing to take.
    assert!(take_free_walls(&mut extras).is_empty());
}

#[test]
fn ids_count_up_and_bad_walls_and_the_limit_are_refused() {
    let mut d = doc();
    assert_eq!(d.add_free_wall(WallKind::Concrete, line()).unwrap(), "f1");
    assert_eq!(d.add_free_wall(WallKind::Concrete, line()).unwrap(), "f2");
    let short = vec![MapPoint::new(0.0, 0.0)];
    assert!(d.add_free_wall(WallKind::Concrete, short).is_err());
    assert_eq!(d.free_walls().len(), 2);
    d.free_walls = vec![FreeWall::new("f1", WallKind::Armco, line()); MAX_FREE_WALLS];
    assert!(d.add_free_wall(WallKind::Armco, line()).is_err());
}

#[test]
fn points_move_insert_and_remove_and_a_refused_edit_changes_nothing() {
    let (mut d, id) = with_wall();
    d.insert_free_point(&id, 1, MapPoint::new(10.0, 8.0))
        .unwrap();
    d.insert_free_point(&id, 3, MapPoint::new(30.0, 8.0))
        .unwrap();
    assert_eq!(d.free_walls()[0].points.len(), 4);
    d.move_free_point(&id, 0, MapPoint::new(-5.0, 0.0)).unwrap();
    assert_eq!(d.free_walls()[0].points[0], MapPoint::new(-5.0, 0.0));
    let before = d.free_walls().to_vec();
    // Too close to a neighbour, a missing point, a missing wall.
    assert!(d.move_free_point(&id, 1, MapPoint::new(-5.2, 0.0)).is_err());
    assert!(d.move_free_point(&id, 9, MapPoint::new(1.0, 1.0)).is_err());
    assert!(
        d.insert_free_point(&id, 9, MapPoint::new(1.0, 1.0))
            .is_err()
    );
    assert!(d.move_free_point("f9", 0, MapPoint::new(1.0, 1.0)).is_err());
    assert_eq!(d.free_walls(), before);
    d.remove_free_point(&id, 1).unwrap();
    d.remove_free_point(&id, 1).unwrap();
    // Two points are the least a wall has; and a point that is not there is an error.
    assert!(d.remove_free_point(&id, 0).is_err());
    assert!(d.remove_free_point(&id, 7).is_err());
    assert_eq!(d.free_walls()[0].points.len(), 2);
}

#[test]
fn kind_height_and_removal() {
    let (mut d, id) = with_wall();
    d.set_free_wall_kind(&id, WallKind::CatchFence).unwrap();
    assert_eq!(
        d.free_walls()[0].height_m,
        WallKind::CatchFence.default_height_m()
    );
    d.set_free_wall_height(&id, 5.0).unwrap();
    assert_eq!(d.free_walls()[0].height_m, 5.0);
    assert!(d.set_free_wall_height(&id, 50.0).is_err());
    assert!(d.set_free_wall_height("f9", 2.0).is_err());
    d.remove_free_wall(&id).unwrap();
    assert!(d.free_walls().is_empty());
    assert!(d.remove_free_wall(&id).is_err());
}
