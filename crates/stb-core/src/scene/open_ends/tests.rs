//! Unit tests for the parent module.
use super::*;
use crate::kn5::NodeKind;
use crate::math::Vec3;
use crate::track::Frame;

/// An open straight road along +X, `length` metres, 10 m wide.
fn road(length: f64) -> Centreline {
    let frames = (0..=length as usize)
        .map(|x| {
            Frame::flat(
                Vec3::new(x as f64, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x as f64,
                5.0,
                5.0,
            )
        })
        .collect();
    Centreline::open(frames).unwrap()
}

/// Position stored in a marker's matrix.
fn position(node: &Node) -> Vec3 {
    let NodeKind::Dummy { matrix } = node.kind else {
        panic!("not a dummy")
    };
    Vec3::new(
        f64::from(matrix[12]),
        f64::from(matrix[13]),
        f64::from(matrix[14]),
    )
}

/// Two slots and two boxes.
const FEW: MarkerLayout = MarkerLayout {
    grid_slots: 2,
    pit_boxes: 2,
};

#[test]
fn open_ends_puts_the_start_past_the_grid_and_the_finish_before_the_end() {
    let shape = GridShape::default();
    let (behind, _) = marker_extent(FEW, &shape);
    let ends = open_ends(1_000.0, FEW, &shape, None, 0.0).unwrap();
    assert!((ends.start_m - (behind + START_MARGIN_M)).abs() < 1e-9);
    assert!((ends.finish_m - (1_000.0 - MIN_FINISH_RUNOUT_M)).abs() < 1e-9);
    // A start line the user placed is kept.
    let placed = open_ends(1_000.0, FEW, &shape, Some(400.0), 0.0).unwrap();
    assert_eq!(placed.start_m, 400.0);
    // A longer run-out moves the finish back from the end.
    let long = open_ends(1_000.0, FEW, &shape, None, 120.0).unwrap();
    assert!((long.finish_m - 880.0).abs() < 1e-9);
}

#[test]
fn open_ends_refuses_a_short_road_or_a_start_with_no_room_behind() {
    let shape = GridShape::default();
    let (behind, ahead) = marker_extent(FEW, &shape);
    let needed = behind + START_MARGIN_M + ahead + MIN_FINISH_RUNOUT_M;
    let short = open_ends(needed - 1.0, FEW, &shape, None, 0.0);
    assert!(matches!(short, Err(SceneError::OpenTooShort(n)) if (n - needed).abs() < 1e-9));
    assert!(open_ends(needed + 1.0, FEW, &shape, None, 0.0).is_ok());
    assert!(matches!(
        open_ends(1_000.0, FEW, &shape, Some(behind - 1.0), 0.0),
        Err(SceneError::OpenTooShort(_))
    ));
    assert!(open_ends(f64::NAN, FEW, &shape, None, 0.0).is_err());
}

#[test]
fn ab_gates_stand_beyond_each_edge_at_the_start_and_finish() {
    let line = road(200.0);
    let ends = RoadEnds {
        start_m: 40.0,
        finish_m: 170.0,
    };
    let nodes = ab_gates(&line, ends, 3);
    let names: Vec<_> = nodes.iter().map(|n| n.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "AC_AB_START_L",
            "AC_AB_START_R",
            "AC_AB_FINISH_L",
            "AC_AB_FINISH_R"
        ]
    );
    // Left is towards -Z when heading +X; each marker a margin past the 5 m half width.
    let side = 5.0 + GATE_MARGIN_M;
    let expected = [(40.0, -side), (40.0, side), (170.0, -side), (170.0, side)];
    for (node, (x, z)) in nodes.iter().zip(expected) {
        let p = position(node);
        assert!(
            (p.x - x).abs() < 1e-4 && (p.z - z).abs() < 1e-4,
            "{} at {p:?}",
            node.name
        );
    }
}

#[test]
fn the_pit_path_runs_from_behind_the_gate_to_a_stretch_past_it() {
    let line = road(400.0);
    let ends = RoadEnds {
        start_m: 80.0,
        finish_m: 370.0,
    };
    let path = ab_pit_path(&line, ends, 60.0);
    // It starts 60 m behind the gate with distance 0 and ends 100 m past it.
    assert!((path[0].position.x - 20.0).abs() < 1e-6 && path[0].distance == 0.0);
    let last = path.last().unwrap();
    assert!((last.position.x - (80.0 + AB_PIT_AHEAD_M)).abs() < 1e-6);
    assert!((last.distance - (60.0 + AB_PIT_AHEAD_M)).abs() < 1e-6);
    assert!(path.windows(2).all(|w| w[1].distance > w[0].distance));
    // It stays on the road: cut at the end, and from the road's start if the grid reaches it.
    let late = ab_pit_path(
        &line,
        RoadEnds {
            start_m: 350.0,
            ..ends
        },
        500.0,
    );
    assert!(late[0].position.x.abs() < 1e-6);
    assert!((late.last().unwrap().position.x - 400.0).abs() < 1e-6);
}
