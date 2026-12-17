//! Unit tests for the parent module.
use super::*;
use crate::acdata::read_fast_lane;
use crate::editor::open_file;
use crate::export::ExportSpec;
use crate::kn5::{NodeKind, read_kn5};
use crate::surface::FlatSurface;

/// The CI hillclimb: nine elements climbing 32 m, saved point-to-point.
const HILLCLIMB: &str =
    include_str!("../../../../../stb-validate/tests/fixtures/hillclimb-point-to-point.stbtrack");

/// An editor holding the hillclimb.
fn hillclimb() -> Editor {
    let mut editor = Editor::default();
    editor.open(open_file(HILLCLIMB).unwrap(), 0).unwrap();
    editor
}

/// The dummy names in the built track's `.kn5`.
fn dummies(built: &crate::editor::BuiltTrack) -> Vec<String> {
    let kn5 = read_kn5(built.files.get("hillclimb.kn5").unwrap()).unwrap();
    kn5.root
        .walk()
        .into_iter()
        .filter(|n| matches!(n.kind, NodeKind::Dummy { .. }))
        .map(|n| n.name.clone())
        .collect()
}

#[test]
fn a_point_to_point_track_exports_its_ab_gates_and_no_lap_gate() {
    let editor = hillclimb();
    assert!(editor.document().is_point_to_point());
    let built = editor.build_export(&ExportSpec::new("hillclimb")).unwrap();
    let names = dummies(&built);
    for gate in [
        "AC_AB_START_L",
        "AC_AB_START_R",
        "AC_AB_FINISH_L",
        "AC_AB_FINISH_R",
    ] {
        assert!(names.iter().any(|n| n == gate), "no {gate}");
    }
    assert!(!names.iter().any(|n| n.starts_with("AC_TIME_")));
    assert!(names.iter().any(|n| n == "AC_START_0"));
    // The road is the whole layout, not a lap restarted at the start line.
    assert!((built.length_m - editor.layout().length_m).abs() < 1e-6);
    // The picker says point-to-point, by the run and by the default tag.
    let ui = String::from_utf8(built.files.get("ui/ui_track.json").unwrap().to_vec()).unwrap();
    assert!(ui.contains("\"run\": \"point-to-point\""), "{ui}");
    assert!(ui.contains(&format!("\"{POINT_TO_POINT_TAG}\"")), "{ui}");
    // The AI line runs from the bottom to the top, its ends far apart.
    let ai = read_fast_lane(built.files.get("ai/fast_lane.ai").unwrap()).unwrap();
    let gap = (ai[0].position - ai[ai.len() - 1].position).length();
    assert!(gap > 100.0, "{gap}");
    // It starts from rest and stops before the road runs out.
    assert!(ai[0].speed.abs() < 1e-6 && ai[ai.len() - 1].speed.abs() < 1e-6);
}

#[test]
fn the_start_gate_sits_past_the_grid_near_the_bottom() {
    let editor = hillclimb();
    let surface = editor.road_surface().unwrap();
    let spec = ExportSpec::new("hillclimb");
    let spec = editor.with_grid(&spec);
    let (road, fitted) = editor.prepare_road(&surface, &spec).unwrap();
    assert!(road.is_open());
    let ends = fitted.scene.ends.unwrap();
    // The first straight is 160 m; the automatic start is near its beginning.
    assert!(ends.start_m > 0.0 && ends.start_m < 160.0, "{ends:?}");
    // The finish leaves the run-out a car at full speed needs to stop.
    let runout = editor.finish_runout_m(&spec.ai).unwrap();
    assert!((ends.finish_m - (road.length() - runout)).abs() < 1e-9);
    assert!(runout > crate::scene::MIN_FINISH_RUNOUT_M, "{runout}");
    assert!(fitted.scene.sector_fractions.is_empty());
}

#[test]
fn a_circuit_still_restarts_at_its_start_line() {
    let editor = super::super::tests::stadium_editor();
    let surface = editor.road_surface().unwrap();
    let (road, fitted) = editor
        .prepare_road(&surface, &ExportSpec::new("stadium"))
        .unwrap();
    assert!(!road.is_open());
    assert!(fitted.scene.ends.is_none());
    assert!(
        !editor
            .export_ai_line(&road, &FlatSurface)
            .unwrap()
            .is_open()
    );
}

#[test]
fn a_point_to_point_track_with_a_pit_lane_is_refused() {
    let mut editor = super::super::tests::stadium_editor();
    editor.add_pit_lane(0, 0).unwrap();
    editor.set_point_to_point(true, 1_000).unwrap();
    let error = editor
        .build_export(&ExportSpec::new("stadium"))
        .unwrap_err();
    assert!(matches!(error, ExportError::PointToPoint(NO_PIT_LANE)));
    assert!(error.to_string().contains("pit lane"));
}

#[test]
fn a_new_track_made_point_to_point_exports() {
    // The starting layout (straight, corner, straight) opened as point-to-point.
    let mut editor = Editor::default();
    editor.set_point_to_point(true, 0).unwrap();
    let built = editor.build_export(&ExportSpec::new("starter"));
    assert!(built.is_ok_and(|b| b.files.get("ai/fast_lane.ai").is_some()));
}

#[test]
fn point_to_point_refusal_names_a_pit_lane_or_ends_that_meet() {
    // A circuit is never refused; made point-to-point its ends meet.
    let mut editor = super::super::tests::stadium_editor();
    assert_eq!(editor.point_to_point_refusal(), None);
    editor.set_point_to_point(true, 1_000).unwrap();
    assert_eq!(editor.point_to_point_refusal(), Some(ENDS_MEET));
    editor.add_pit_lane(0, 2_000).unwrap();
    assert_eq!(editor.point_to_point_refusal(), Some(NO_PIT_LANE));
    // The hillclimb's ends are far apart.
    assert_eq!(hillclimb().point_to_point_refusal(), None);
}

#[test]
fn every_ci_circuit_made_point_to_point_is_refused_with_its_reason() {
    // Opening a real circuit leaves its ends together: export says so, before a kerb,
    // an area or the land trips over the overlap.
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../stb-validate/tests/fixtures"
    );
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let mut editor = Editor::default();
        let text = std::fs::read_to_string(&path).unwrap();
        editor.open(open_file(&text).unwrap(), 0).unwrap();
        if editor.document().is_point_to_point() {
            continue;
        }
        editor.set_point_to_point(true, 1).unwrap();
        let error = editor.build_export(&ExportSpec::new("t")).unwrap_err();
        assert!(
            matches!(error, ExportError::PointToPoint(ENDS_MEET | NO_PIT_LANE)),
            "{path:?}: {error}"
        );
    }
}

#[test]
fn named_corners_on_a_point_to_point_road_count_from_its_start() {
    // Names on the first and last elements: each part runs forwards inside the run.
    let mut editor = hillclimb();
    let last = editor.document().ids().len() - 1;
    editor.set_corner_name(0, "Bottom", 1).unwrap();
    editor.set_corner_name(last, "Top", 2).unwrap();
    let surface = editor.road_surface().unwrap();
    let (road, spec) = editor
        .prepare_road(&surface, &ExportSpec::new("hillclimb"))
        .unwrap();
    let spec = editor.with_corner_sections(spec, &road);
    assert_eq!(spec.sections.len(), 2);
    assert!(spec.sections[0].start.abs() < 1e-9 && spec.sections[0].text == "Bottom");
    for part in &spec.sections {
        assert!(part.start < part.end && part.end <= 1.0, "{part:?}");
    }
}

#[test]
fn a_point_to_point_export_has_boxes_on_the_grid_and_a_pit_lane_line() {
    // T-193: practice spawns in a box, so the boxes stand behind the gate; Time Attack wants pit_lane.ai.
    let editor = hillclimb();
    let built = editor.build_export(&ExportSpec::new("hillclimb")).unwrap();
    let kn5 = read_kn5(built.files.get("hillclimb.kn5").unwrap()).unwrap();
    let place = |name: &str| {
        let node = kn5
            .root
            .walk()
            .into_iter()
            .find(|n| n.name == name)
            .unwrap();
        let NodeKind::Dummy { matrix } = node.kind else {
            panic!("not a dummy")
        };
        (matrix[12], matrix[14])
    };
    assert_eq!(place("AC_PIT_0"), place("AC_START_0"));
    assert_eq!(place("AC_PIT_1"), place("AC_START_1"));
    // The AI pit line is written, and with it a limit of its own.
    assert!(built.files.get("ai/pit_lane.ai").is_some());
}

#[test]
fn a_circuit_without_a_pit_lane_gets_no_pit_lane_line() {
    let spec = ExportSpec::new("stadium");
    assert!(
        Editor::with_open_road_pit_ai(spec, &{
            use crate::track::{CentrelineSource, OvalSpec};
            OvalSpec::default().centreline().unwrap()
        })
        .pit_ai
        .is_none()
    );
}
