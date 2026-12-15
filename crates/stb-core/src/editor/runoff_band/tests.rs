//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::ground::{BAND_POINT_SPACING_M, MAX_OFFSET_M};
use crate::layout::build_layout;
use crate::pit::test_support::{STRAIGHT_M, ids, stadium_spec};

/// The stadium document and its layout, with no areas.
fn stadium() -> (Document, Layout) {
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    (doc, layout)
}

/// An editor on the stadium, with no areas.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let (doc, _) = stadium();
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn a_band_is_an_area_with_every_point_the_same_width_out() {
    let (mut doc, layout) = stadium();
    let id = doc
        .add_runoff_band(
            SurfaceKind::Grass,
            Side::Right,
            (Station::new("e1", 0.25), Station::new("e1", 0.75)),
            5.0,
            &layout,
        )
        .unwrap();
    let area = &doc.runoff_areas()[0];
    assert_eq!((id.as_str(), area.name.as_str()), ("a1", "Grass 1"));
    assert_eq!((area.side, area.surface), (Side::Right, SurfaceKind::Grass));
    assert_eq!(area.start, Station::new("e1", 0.25));
    assert_eq!(area.end, Station::new("e1", 0.75));
    assert!(
        area.points
            .iter()
            .all(|p| p.offset_m == 5.0 && p.height_offset_m == 0.0)
    );
    // The first point is a width in from the start anchor (a 45 degree end).
    let first_s = area.points[0].at.fraction * STRAIGHT_M;
    assert!((first_s - (0.25 * STRAIGHT_M + 5.0)).abs() < 1e-9);
    let spacing = (area.points[1].at.fraction - area.points[0].at.fraction) * STRAIGHT_M;
    assert!(spacing <= BAND_POINT_SPACING_M + 1e-9);
}

#[test]
fn a_band_round_a_corner_and_through_the_start_line_builds() {
    let (mut doc, layout) = stadium();
    // Outside of the first hairpin, from the end of the first straight onto the second.
    doc.add_runoff_band(
        SurfaceKind::Gravel,
        Side::Right,
        (Station::new("e1", 0.9), Station::new("e3", 0.1)),
        12.0,
        &layout,
    )
    .unwrap();
    // From the last hairpin through the start line: the end is behind the start.
    doc.add_runoff_band(
        SurfaceKind::Asphalt,
        Side::Left,
        (Station::new("e4", 0.8), Station::new("e1", 0.1)),
        3.0,
        &layout,
    )
    .unwrap();
    let through = &doc.runoff_areas()[1];
    assert_eq!(through.end, Station::new("e1", 0.1));
    assert!(through.points.iter().any(|p| p.at.element == "e1"));
    assert!(through.points.iter().any(|p| p.at.element == "e4"));
}

#[test]
fn bands_that_are_off_track_too_short_too_wide_or_unbuildable_are_refused() {
    let (mut doc, layout) = stadium();
    let mut add = |start: Station, end: Station, width_m: f64| {
        doc.add_runoff_band(
            SurfaceKind::Sand,
            Side::Left,
            (start, end),
            width_m,
            &layout,
        )
    };
    let refused_with = |error: AreaError| Err(EditError::BadField(error.to_string()));
    assert_eq!(
        add(Station::new("e9", 0.1), Station::new("e1", 0.2), 5.0),
        Err(off_track())
    );
    assert_eq!(
        add(Station::new("e1", 0.1), Station::new("e9", 0.2), 5.0),
        Err(off_track())
    );
    assert_eq!(
        add(Station::new("e1", 0.1), Station::new("e1", 0.101), 5.0),
        refused_with(AreaError::TooShort)
    );
    assert_eq!(
        add(
            Station::new("e1", 0.1),
            Station::new("e1", 0.5),
            MAX_OFFSET_M * 2.0
        ),
        refused_with(AreaError::BadNumber)
    );
    // Wider than the inside of the hairpin: the boundary runs over the other side.
    assert!(add(Station::new("e2", 0.1), Station::new("e2", 0.9), 400.0).is_err());
    assert!(doc.runoff_areas().is_empty());
}

#[test]
fn an_open_layouts_band_must_run_in_driving_order() {
    let mut spec = stadium_spec();
    spec.closed = false;
    let doc = Document::from_track(spec, ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    let mut doc = doc;
    let backwards = doc.add_runoff_band(
        SurfaceKind::Grass,
        Side::Right,
        (Station::new("e3", 0.5), Station::new("e1", 0.5)),
        4.0,
        &layout,
    );
    assert_eq!(
        backwards,
        Err(EditError::BadField(AreaError::TooShort.to_string()))
    );
}

#[test]
fn set_runoff_width_evens_out_an_area_and_refuses_bad_widths() {
    let (mut doc, layout) = stadium();
    doc.add_runoff_band(
        SurfaceKind::Grass,
        Side::Right,
        (Station::new("e1", 0.2), Station::new("e1", 0.6)),
        5.0,
        &layout,
    )
    .unwrap();
    doc.set_runoff_width("a1", 9.0, &layout).unwrap();
    assert!(
        doc.runoff_areas()[0]
            .points
            .iter()
            .all(|p| p.offset_m == 9.0)
    );
    assert!(doc.set_runoff_width("a1", 0.0, &layout).is_err());
    assert!(doc.set_runoff_width("a9", 3.0, &layout).is_err());
    assert!(
        doc.runoff_areas()[0]
            .points
            .iter()
            .all(|p| p.offset_m == 9.0)
    );
}

#[test]
fn the_editor_adds_a_band_as_one_undo_step() {
    let mut e = editor();
    let anchors = (Station::new("e1", 0.2), Station::new("e1", 0.6));
    e.add_runoff_band(SurfaceKind::Gravel, Side::Left, anchors, 4.0, 1)
        .unwrap();
    assert_eq!(e.document().runoff_areas().len(), 1);
    assert!(e.undo());
    assert!(e.document().runoff_areas().is_empty());
}

#[test]
fn a_width_slider_drag_is_one_undo_step() {
    let mut e = editor();
    let anchors = (Station::new("e1", 0.2), Station::new("e1", 0.6));
    e.add_runoff_band(SurfaceKind::Grass, Side::Right, anchors, 4.0, 1)
        .unwrap();
    for (k, width) in [5.0, 6.0, 7.0].into_iter().enumerate() {
        e.set_runoff_width("a1", width, 10_000 + k as u64 * 10)
            .unwrap();
    }
    let out = |e: &Editor| e.document().runoff_areas()[0].points[0].offset_m;
    assert_eq!(out(&e), 7.0);
    assert!(e.undo());
    assert_eq!(out(&e), 4.0);
}
