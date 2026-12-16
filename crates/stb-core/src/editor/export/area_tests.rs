//! Unit tests for exporting drivable off-track areas from the editor.

use super::*;
use crate::editor::open_file;
use crate::export::ExportSpec;
use crate::ground::{AreaError, BoundaryPoint, RoadRef, RunoffArea, SurfaceKind};
use crate::kn5::read_kn5;
use crate::layout::Station;
use crate::pit::Side;

/// A closed stadium circuit: two 300 m straights joined by two left 180° corners.
const STADIUM: &str = r#"{"format": "stb-track", "version": 2, "track": {"closed": true, "elements": [
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e0"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e1"},
    {"kind": "straight", "widthM": 10, "lengthM": 300, "id": "e2"},
    {"kind": "corner", "widthM": 10, "direction": "left", "tightness": 0.5, "turnDeg": 180,
      "radiusChange": 0, "widthChange": 0, "apexType": "single", "id": "e3"}]}}"#;

/// An area on the outside (right) of the first corner, its points `out_m` metres out.
fn area(id: &str, surface: SurfaceKind, layer: u32, out_m: f64) -> RunoffArea {
    RunoffArea {
        id: id.to_owned(),
        name: format!("Area {id}"),
        surface,
        layer,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e1", 0.1),
        end: Station::new("e1", 0.9),
        points: [0.3, 0.5, 0.7]
            .map(|f| BoundaryPoint {
                at: Station::new("e1", f),
                offset_m: out_m,
                height_offset_m: 0.0,
            })
            .to_vec(),
    }
}

/// An editor holding the stadium with `areas`.
fn editor(areas: Vec<RunoffArea>) -> Editor {
    let mut doc = open_file(STADIUM).unwrap();
    doc.set_runoff_areas(areas).unwrap();
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    editor
}

/// A small export spec, so the tests stay quick.
fn spec() -> ExportSpec {
    let mut spec = ExportSpec::new("areas");
    spec.texture_side = 16;
    spec
}

#[test]
fn a_gravel_trap_behind_runoff_exports_with_its_own_surfaces() {
    let ed = editor(vec![
        area("a1", SurfaceKind::Gravel, 0, 30.0),
        area("a2", SurfaceKind::Asphalt, 1, 8.0),
    ]);
    let built = ed.build_export(&spec()).unwrap();
    let kn5 = read_kn5(built.files.get("areas.kn5").unwrap()).unwrap();
    let names: Vec<String> = kn5.root.walk().iter().map(|n| n.name.clone()).collect();
    assert!(names.iter().any(|n| n.starts_with("01GRAVEL")));
    assert!(names.iter().any(|n| n.starts_with("01RUNOFF")));
    // Road, grass and their six layers; the three areas and their four (T-165); the
    // boundary wall's concrete; and the white paint of the edge line (T-231).
    assert_eq!(kn5.textures.len(), 17);
    let ini = String::from_utf8_lossy(built.files.get("data/surfaces.ini").unwrap()).into_owned();
    assert!(ini.contains("KEY=GRAVEL") && ini.contains("KEY=RUNOFF"));
}

#[test]
fn a_track_without_areas_exports_as_before() {
    let built = editor(vec![]).build_export(&spec()).unwrap();
    let kn5 = read_kn5(built.files.get("areas.kn5").unwrap()).unwrap();
    // No area textures or grain layers: road, grass and their six layers, and the
    // boundary wall's concrete, and the edge line's white paint (T-231).
    assert_eq!(kn5.textures.len(), 10);
}

#[test]
fn an_area_that_cannot_build_stops_the_export_by_name() {
    let mut bad = area("a1", SurfaceKind::Sand, 0, 30.0);
    bad.end = bad.start.clone();
    let err = editor(vec![bad]).build_export(&spec()).unwrap_err();
    assert!(matches!(err, ExportError::Area(ref name, AreaError::TooShort) if name == "Area a1"));
}
