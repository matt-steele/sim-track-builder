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
