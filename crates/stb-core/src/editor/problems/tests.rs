//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::ground::{BoundaryPoint, RoadRef, RunoffArea, SurfaceKind};
use crate::kerb::{Kerb, KerbLook, KerbProfile};
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};
use crate::wall::{Wall, WallKind};

/// A document of the stadium with nothing on it.
fn document() -> Document {
    Document::from_track(stadium_spec(), ids(), FileMeta::default())
}

/// An editor holding `doc`.
fn editor(doc: Document) -> Editor {
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    editor
}

/// A kerb from element `e2` at 0.5 back to `e1` at 0.2: fine on a circuit, backwards on an open road.
fn back_kerb() -> Kerb {
    Kerb {
        id: "k1".to_owned(),
        side: Side::Left,
        start: Station::new("e2", 0.5),
        end: Station::new("e1", 0.2),
        width_m: 1.0,
        height_m: 0.05,
        profile: KerbProfile::Flat,
        look: KerbLook::default(),
    }
}

/// An area whose ends are 0.001 of an element apart, under the shortest span.
fn short_area() -> RunoffArea {
    RunoffArea {
        id: "a1".to_owned(),
        name: "Gravel trap 3".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Right,
        start: Station::new("e2", 0.500),
        end: Station::new("e2", 0.501),
        points: vec![BoundaryPoint {
            at: Station::new("e2", 0.5005),
            offset_m: 20.0,
            height_offset_m: 0.0,
        }],
    }
}

/// `problems` without the open road's own.
fn without_road(problems: Vec<Problem>) -> Vec<Problem> {
    problems
        .into_iter()
        .filter(|p| p.kind != ProblemKind::OpenRoad)
        .collect()
}

#[test]
fn a_clean_document_has_no_problems() {
    assert!(editor(document()).export_problems().is_empty());
}

#[test]
fn a_backwards_kerb_is_listed_with_its_place_and_clears_when_fixed() {
    let mut doc = document();
    doc.set_kerbs(vec![back_kerb()]).unwrap();
    let mut ed = editor(doc);
    assert!(ed.export_problems().is_empty(), "wraps on a circuit");
    ed.set_point_to_point(true, 1_000).unwrap();
    // The open road's own problem (its ends meet) is not what is tested here.
    let problems = without_road(ed.export_problems());
    assert_eq!(problems.len(), 1);
    let p = &problems[0];
    assert_eq!((p.kind, p.id.as_str()), (ProblemKind::Kerb, "k1"));
    assert!(p.message.contains("ends before it starts"));
    // The place is the kerb's start, so the message names it.
    let s = p.lap_m.expect("on the layout");
    assert!(
        p.located_message()
            .contains(&format!("{s:.0} m round the lap"))
    );
    let (x, y) = ed.layout().point_at(s);
    assert_eq!(p.at, Some([x, y]));
    // Undoing the switch clears it.
    assert!(ed.undo());
    assert!(ed.export_problems().is_empty());
}

#[test]
fn an_area_with_close_ends_is_listed_by_name() {
    let mut doc = document();
    doc.set_runoff_areas(vec![short_area()]).unwrap();
    let problems = editor(doc).export_problems();
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, ProblemKind::Area);
    assert!(problems[0].message.starts_with("area Gravel trap 3: "));
    assert!(problems[0].lap_m.is_some());
}

#[test]
fn a_wall_that_does_not_fit_is_listed() {
    let mut doc = document();
    let wall = Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e2", 0.5),
        Station::new("e1", 0.2),
    );
    doc.set_walls(vec![wall]).unwrap();
    let mut ed = editor(doc);
    ed.set_point_to_point(true, 1_000).unwrap();
    // The open road's own problem (its ends meet) is not what is tested here.
    let problems = without_road(ed.export_problems());
    assert_eq!(problems.len(), 1);
    assert_eq!(problems[0].kind, ProblemKind::Wall);
    assert!(problems[0].message.starts_with("wall "));
}

/// Adds a sector line `from_start_m` metres past the start line, as the editor measures it.
fn add_line_after_start(ed: &mut Editor, from_start_m: f64) {
    let lap = ed.layout().length_m;
    let s = (ed.timing_origin_s() + from_start_m).rem_euclid(lap);
    let at = ed.station_at_s(s).unwrap();
    ed.add_sector_line(at, 1_000).unwrap();
}

#[test]
fn a_sector_line_next_to_the_start_line_is_listed() {
    let mut ed = editor(document());
    add_line_after_start(&mut ed, 2.0);
    add_line_after_start(&mut ed, 300.0);
    let problems = ed.export_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        (problems[0].kind, problems[0].id.as_str()),
        (ProblemKind::Sector, "s1")
    );
    assert!(problems[0].message.contains("only"));
}

#[test]
fn the_last_sector_is_blamed_on_the_last_line() {
    let mut ed = editor(document());
    let lap = ed.layout().length_m;
    add_line_after_start(&mut ed, 300.0);
    add_line_after_start(&mut ed, lap - 2.0);
    let problems = ed.export_problems();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(problems[0].id, "s2");
}

#[test]
fn a_pit_lane_on_a_point_to_point_track_is_listed_at_the_road_start() {
    let mut ed = editor(document());
    ed.add_pit_lane(0, 1_000).unwrap();
    assert!(ed.export_problems().is_empty(), "fine on a circuit");
    ed.set_point_to_point(true, 2_000).unwrap();
    let problems = ed.export_problems();
    let p = problems
        .iter()
        .find(|p| p.kind == ProblemKind::OpenRoad)
        .expect("listed");
    assert_eq!((p.id.as_str(), p.lap_m), (OPEN_ROAD_ID, Some(0.0)));
    assert!(p.message.contains("pit lane"));
}

#[test]
fn kind_names_are_the_ui_words() {
    let names: Vec<_> = [
        ProblemKind::Kerb,
        ProblemKind::Area,
        ProblemKind::Wall,
        ProblemKind::Sector,
        ProblemKind::OpenRoad,
    ]
    .map(ProblemKind::name)
    .into();
    assert_eq!(names, ["kerb", "area", "wall", "sector", "road"]);
}

#[test]
fn a_problem_without_a_place_has_a_bare_message() {
    let p = Problem {
        kind: ProblemKind::Kerb,
        id: "k9".to_owned(),
        message: "kerb k9 is not on the track".to_owned(),
        lap_m: None,
        at: None,
    };
    assert_eq!(p.located_message(), "kerb k9 is not on the track");
}
