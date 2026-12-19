//! Unit tests for the parent module.
use super::*;

/// A straight path along +X of `length` metres that climbs `rise` metres, one sample a metre.
fn ramp(kind: PathKind, closed: bool, length: usize, rise: f64) -> CameraPath {
    let samples = (0..=length)
        .map(|i| PathSample {
            s: i as f64,
            surface: Vec3::new(i as f64, rise * i as f64 / length as f64, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
        })
        .collect();
    CameraPath::new(kind, closed, samples, Vec::new()).unwrap()
}

/// A marker of `kind` at `s`.
fn marker(s: f64, kind: MarkerKind) -> Marker {
    Marker {
        s,
        kind,
        label: String::new(),
    }
}

#[test]
fn a_path_needs_two_samples_and_some_length() {
    let at = |s: f64| PathSample {
        s,
        surface: Vec3::new(s, 0.0, 0.0),
        up: Vec3::new(0.0, 1.0, 0.0),
    };
    assert!(CameraPath::new(PathKind::PitLane, false, vec![at(0.0)], vec![]).is_none());
    assert!(CameraPath::new(PathKind::PitLane, false, vec![at(0.0), at(0.0)], vec![]).is_none());
    assert!(CameraPath::new(PathKind::PitLane, false, vec![], vec![]).is_none());
}

#[test]
fn new_counts_distance_from_the_first_sample_and_orders_markers() {
    let at = |s: f64| PathSample {
        s,
        surface: Vec3::new(s, 0.0, 0.0),
        up: Vec3::new(0.0, 1.0, 0.0),
    };
    let markers = vec![
        marker(8.0, MarkerKind::PitExit),
        marker(2.0, MarkerKind::PitEntry),
    ];
    let path = CameraPath::new(PathKind::PitLane, false, vec![at(5.0), at(15.0)], markers).unwrap();
    assert_eq!(path.length_m(), 10.0);
    assert_eq!(path.markers()[0].kind, MarkerKind::PitEntry);
    assert_eq!(path.kind(), PathKind::PitLane);
    assert!(!path.is_closed());
}

#[test]
fn surface_at_blends_between_samples_and_holds_an_open_paths_ends() {
    let path = ramp(PathKind::PitLane, false, 10, 10.0);
    assert!((path.surface_at(2.5).0.x - 2.5).abs() < 1e-9);
    assert!((path.surface_at(2.5).0.y - 2.5).abs() < 1e-9);
    assert!((path.surface_at(-4.0).0.x).abs() < 1e-9);
    assert!((path.surface_at(99.0).0.x - 10.0).abs() < 1e-9);
}

#[test]
fn a_closed_path_wraps() {
    let path = ramp(PathKind::RacingLine, true, 10, 0.0);
    assert!((path.surface_at(12.0).0.x - 2.0).abs() < 1e-9);
    assert!((path.surface_at(-1.0).0.x - 9.0).abs() < 1e-9);
    assert!(path.is_closed());
}

#[test]
fn the_pose_faces_along_the_path_and_lifts_the_eyes() {
    // A 45 degree climb: forward points up the slope, the eyes sit 2 m above the surface.
    let path = ramp(PathKind::PitLane, false, 20, 20.0);
    let pose = path.pose(10.0, 2.0);
    assert!((pose.forward.length() - 1.0).abs() < 1e-9);
    assert!((pose.forward.y - pose.forward.x).abs() < 1e-9);
    assert!((pose.eye.y - (10.0 + 2.0)).abs() < 1e-9);
    assert!((pose.up.length() - 1.0).abs() < 1e-9);
}

#[test]
fn next_marker_finds_the_nearest_of_a_kind_either_way() {
    let markers = vec![
        marker(2.0, MarkerKind::PitBox),
        marker(5.0, MarkerKind::PitEntry),
        marker(8.0, MarkerKind::PitBox),
    ];
    let samples = ramp(PathKind::PitLane, false, 10, 0.0).samples;
    let path = CameraPath::new(PathKind::PitLane, false, samples, markers).unwrap();
    assert_eq!(path.next_marker(0.0, true, MarkerKind::PitBox), Some(2.0));
    assert_eq!(path.next_marker(2.0, true, MarkerKind::PitBox), Some(8.0));
    assert_eq!(path.next_marker(8.0, true, MarkerKind::PitBox), None);
    assert_eq!(path.next_marker(8.0, false, MarkerKind::PitBox), Some(2.0));
    assert_eq!(path.next_marker(2.0, false, MarkerKind::PitBox), None);
}

#[test]
fn a_stretch_of_a_loop_runs_across_its_start() {
    // 5 m before to 5 m after the start of a 10 m loop is 10 m long and passes the join.
    let path = ramp(PathKind::RacingLine, true, 10, 0.0);
    let run = path.stretch(PathKind::PitRun, -5.0, 5.0).unwrap();
    assert_eq!(run.length_m(), 10.0);
    assert!(!run.is_closed());
    assert!((run.surface_at(0.0).0.x - 5.0).abs() < 1e-9);
    assert!((run.surface_at(5.0).0.x - 0.0).abs() < 1e-9);
}

#[test]
fn a_stretch_of_an_open_path_holds_its_ends_and_may_be_empty() {
    let path = ramp(PathKind::RacingLine, false, 10, 0.0);
    let run = path.stretch(PathKind::PitRun, -5.0, 4.0).unwrap();
    assert_eq!(run.length_m(), 4.0);
    assert!(path.stretch(PathKind::PitRun, 20.0, 30.0).is_none());
}

#[test]
fn chain_joins_parts_and_shifts_their_markers() {
    let first = ramp(PathKind::PitLane, false, 4, 0.0);
    let mut second = ramp(PathKind::PitLane, false, 6, 0.0);
    second.markers.push(marker(3.0, MarkerKind::PitBox));
    let joined = CameraPath::chain(PathKind::PitRun, &[first, second]).unwrap();
    assert_eq!(joined.length_m(), 10.0);
    assert_eq!(joined.kind(), PathKind::PitRun);
    assert_eq!(joined.markers()[0].s, 7.0);
    // No duplicated sample at the join.
    assert_eq!(joined.samples.len(), 11);
    assert!(CameraPath::chain(PathKind::PitRun, &[]).is_none());
}

#[test]
fn kinds_round_trip_through_their_ids() {
    for kind in PathKind::ALL {
        assert_eq!(PathKind::from_id(kind.id()), Some(kind));
        assert!(!kind.label().is_empty());
    }
    assert_eq!(PathKind::from_id("nope"), None);
    assert!(!PathKind::RacingLine.has_pit());
    assert!(PathKind::PitRun.has_pit());
}

#[test]
fn marker_kinds_have_ids_and_say_whether_they_are_pit() {
    for kind in [
        MarkerKind::StartFinish,
        MarkerKind::Sector,
        MarkerKind::Corner,
    ] {
        assert!(!kind.is_pit());
    }
    assert_eq!(MarkerKind::Sector.id(), "sector");
    assert_eq!(MarkerKind::Corner.id(), "corner");
    for kind in [
        MarkerKind::PitEntry,
        MarkerKind::PitExit,
        MarkerKind::PitBox,
        MarkerKind::SpeedLimit,
    ] {
        assert!(kind.is_pit());
    }
    assert_eq!(MarkerKind::PitBox.id(), "box");
    assert_eq!(MarkerKind::StartFinish.id(), "start");
    assert_eq!(MarkerKind::PitEntry.id(), "pit_entry");
    assert_eq!(MarkerKind::PitExit.id(), "pit_exit");
    assert_eq!(MarkerKind::SpeedLimit.id(), "limit");
}

#[test]
fn marker_kinds_round_trip_through_their_ids() {
    for kind in MarkerKind::ALL {
        assert_eq!(MarkerKind::from_id(kind.id()), Some(kind));
    }
    assert_eq!(MarkerKind::from_id("nope"), None);
}
