//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::ground::{BoundaryPoint, SurfaceKind};
use crate::layout::{Station, build_layout};
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document and its layout, with no areas.
fn stadium() -> (Document, Layout) {
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    (doc, layout)
}

/// Adds a band between two stations and returns its id.
fn band(doc: &mut Document, layout: &Layout, ends: (Station, Station), width: f64) -> String {
    doc.add_runoff_band(SurfaceKind::Grass, Side::Right, ends, width, layout)
        .unwrap()
}

/// Most points a straight band keeps: three shaping each end's ramp, as the smooth
/// outline needs one more than a Catmull-Rom curve did to hold the ramp within tolerance.
const STRAIGHT_BAND_KEEPS: usize = 6;

/// The points of the first area.
fn points(doc: &Document) -> &[BoundaryPoint] {
    &doc.runoff_areas()[0].points
}

#[test]
fn a_band_along_a_straight_keeps_only_the_points_that_shape_its_ends() {
    let (mut doc, layout) = stadium();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.9));
    let id = band(&mut doc, &layout, ends, 5.0);
    let before = points(&doc).len();
    assert!(before > 2);
    let removed = doc.simplify_runoff(&id, &layout).unwrap();
    // The ends' ramps keep a few points; the long level stretch between them goes.
    assert!(removed >= before - STRAIGHT_BAND_KEEPS && points(&doc).len() <= STRAIGHT_BAND_KEEPS);
    // Run again: the new outline is the reference, so at most a last point may still go.
    assert!(doc.simplify_runoff(&id, &layout).unwrap() <= 1);
}

#[test]
fn a_band_round_a_corner_stays_within_the_tolerance() {
    let (mut doc, layout) = stadium();
    let ends = (Station::new("e1", 0.9), Station::new("e3", 0.1));
    let id = band(&mut doc, &layout, ends, 12.0);
    let reference = doc
        .outer_plan(&doc.runoff_areas()[0].clone(), &layout)
        .unwrap();
    let before = points(&doc).len();
    let removed = doc.simplify_runoff(&id, &layout).unwrap();
    assert!(removed > 0 && removed < before - 2);
    let after = doc
        .outer_plan(&doc.runoff_areas()[0].clone(), &layout)
        .unwrap();
    assert!(max_deviation_m(&reference, &after) <= SIMPLIFY_TOLERANCE_M);
}

#[test]
fn points_with_a_height_offset_and_their_neighbours_stay() {
    let (mut doc, layout) = stadium();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.9));
    let id = band(&mut doc, &layout, ends, 5.0);
    let raised = points(&doc).len() / 2;
    doc.set_runoff_height(&id, raised, 0.5, &layout).unwrap();
    doc.simplify_runoff(&id, &layout).unwrap();
    let kept = points(&doc);
    assert!(kept.iter().any(|p| p.height_offset_m == 0.5));
    assert!(kept.len() >= 3);
}

#[test]
fn an_unknown_or_unbuildable_area_is_refused() {
    let (mut doc, layout) = stadium();
    assert!(doc.simplify_runoff("a9", &layout).is_err());
    // A band with a point off the track no longer builds.
    let ends = (Station::new("e2", 0.1), Station::new("e2", 0.9));
    let id = band(&mut doc, &layout, ends, 5.0);
    doc.runoff[0].points[0].at = Station::new("zz", 0.5);
    assert_eq!(doc.simplify_runoff(&id, &layout), Err(unmeasurable()));
}

#[test]
fn the_editor_simplifies_as_one_undo_step() {
    let mut editor = Editor::default();
    let (mut doc, layout) = stadium();
    let ends = (Station::new("e1", 0.1), Station::new("e1", 0.9));
    let id = band(&mut doc, &layout, ends, 5.0);
    editor.open(doc, 0).unwrap();
    let removed = editor.simplify_runoff(&id, 1).unwrap();
    assert!(removed > 0);
    assert!(editor.document().runoff_areas()[0].points.len() <= STRAIGHT_BAND_KEEPS);
    assert!(editor.undo());
    assert!(editor.document().runoff_areas()[0].points.len() > 2);
    // Each simplify that drops points is one undo step; one that drops none is no step.
    let original = editor.document().runoff_areas()[0].points.len();
    let first = editor.simplify_runoff(&id, 2).unwrap();
    assert!(first > 0);
    assert!(editor.undo());
    assert_eq!(editor.document().runoff_areas()[0].points.len(), original);
}
