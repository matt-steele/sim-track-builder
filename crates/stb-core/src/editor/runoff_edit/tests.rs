//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::layout::build_layout;
use crate::pit::test_support::{ids, stadium_spec};

/// A point on `element`, `fraction` along it, `offset_m` out.
fn point(element: &str, fraction: f64, offset_m: f64) -> BoundaryPoint {
    BoundaryPoint {
        at: Station::new(element, fraction),
        offset_m,
        height_offset_m: 0.0,
    }
}

/// The stadium document, its layout, and one gravel trap `a1` on the outside of the
/// first hairpin.
fn with_trap() -> (Document, Layout) {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    let id = doc
        .add_runoff_area(
            SurfaceKind::Gravel,
            Side::Right,
            (Station::new("e2", 0.1), Station::new("e2", 0.9)),
            vec![point("e2", 0.3, 20.0), point("e2", 0.7, 20.0)],
            &layout,
        )
        .unwrap();
    assert_eq!(id, "a1");
    (doc, layout)
}

#[test]
fn new_areas_get_ids_names_and_the_top_layer() {
    let (mut doc, layout) = with_trap();
    let id = doc
        .add_runoff_area(
            SurfaceKind::Gravel,
            Side::Left,
            (Station::new("e1", 0.2), Station::new("e1", 0.4)),
            vec![point("e1", 0.3, 8.0)],
            &layout,
        )
        .unwrap();
    let areas = doc.runoff_areas();
    assert_eq!(id, "a2");
    assert_eq!(areas[0].name, "Gravel trap 1");
    assert_eq!(
        (areas[1].name.as_str(), areas[1].layer),
        ("Gravel trap 2", 2)
    );
    assert_eq!(areas[1].road, RoadRef::Track);
}

#[test]
fn an_area_that_does_not_build_or_is_one_too_many_is_refused() {
    let (mut doc, layout) = with_trap();
    // Anchors 1 m apart: too short a stretch of edge.
    let error = doc
        .add_runoff_area(
            SurfaceKind::Sand,
            Side::Left,
            (Station::new("e1", 0.2), Station::new("e1", 0.2025)),
            vec![point("e1", 0.3, 8.0)],
            &layout,
        )
        .unwrap_err();
    assert_eq!(error, refused(&AreaError::TooShort));
    let mut full = doc.runoff_areas()[0].clone();
    let many: Vec<RunoffArea> = (0..MAX_AREAS)
        .map(|i| {
            full.id = format!("a{}", i + 1);
            full.clone()
        })
        .collect();
    doc.set_runoff_areas(many).unwrap();
    let too_many = doc.add_runoff_area(
        SurfaceKind::Sand,
        Side::Left,
        (Station::new("e1", 0.2), Station::new("e1", 0.4)),
        vec![point("e1", 0.3, 8.0)],
        &layout,
    );
    assert!(too_many.unwrap_err().to_string().contains("at most"));
}

#[test]
fn areas_rename_change_surface_and_go() {
    let (mut doc, _) = with_trap();
    doc.rename_runoff_area("a1", "  Turn 2 trap ").unwrap();
    assert_eq!(doc.runoff_areas()[0].name, "Turn 2 trap");
    assert!(doc.rename_runoff_area("a1", "   ").is_err());
    let long = "x".repeat(MAX_AREA_NAME_CHARS + 1);
    assert!(doc.rename_runoff_area("a1", &long).is_err());
    doc.set_runoff_surface("a1", SurfaceKind::Sand).unwrap();
    assert_eq!(doc.runoff_areas()[0].surface, SurfaceKind::Sand);
    assert_eq!(
        doc.set_runoff_surface("a9", SurfaceKind::Sand),
        Err(no_area("a9"))
    );
    doc.remove_runoff_area("a1").unwrap();
    assert!(doc.runoff_areas().is_empty());
    assert!(doc.remove_runoff_area("a1").is_err());
}

#[test]
fn layers_shift_by_swapping_with_a_neighbour() {
    let (mut doc, layout) = with_trap();
    doc.add_runoff_area(
        SurfaceKind::Asphalt,
        Side::Left,
        (Station::new("e1", 0.1), Station::new("e1", 0.9)),
        vec![point("e1", 0.5, 6.0)],
        &layout,
    )
    .unwrap();
    let layers = |d: &Document| d.runoff_areas().iter().map(|a| a.layer).collect::<Vec<_>>();
    assert_eq!(layers(&doc), [1, 2]);
    doc.shift_runoff_layer("a1", true).unwrap();
    assert_eq!(layers(&doc), [2, 1]);
    // Already on top: nothing moves. Then back down.
    doc.shift_runoff_layer("a1", true).unwrap();
    assert_eq!(layers(&doc), [2, 1]);
    doc.shift_runoff_layer("a1", false).unwrap();
    doc.shift_runoff_layer("a1", false).unwrap();
    assert_eq!(layers(&doc), [1, 2]);
    assert!(doc.shift_runoff_layer("a9", true).is_err());
    assert_eq!(stack_order(doc.runoff_areas()), [0, 1]);
}

#[test]
fn anchors_slide_and_points_move_insert_and_go() {
    let (mut doc, layout) = with_trap();
    doc.set_runoff_anchor("a1", AreaEnd::Start, Station::new("e2", 0.05), &layout)
        .unwrap();
    doc.set_runoff_anchor("a1", AreaEnd::End, Station::new("e2", 0.95), &layout)
        .unwrap();
    let area = &doc.runoff_areas()[0];
    assert_eq!((area.start.fraction, area.end.fraction), (0.05, 0.95));
    doc.insert_runoff_point("a1", 1, point("e2", 0.5, 30.0), &layout)
        .unwrap();
    assert_eq!(doc.runoff_areas()[0].points[1].offset_m, 30.0);
    doc.move_runoff_point("a1", 1, Station::new("e2", 0.55), 25.0, &layout)
        .unwrap();
    doc.set_runoff_height("a1", 1, 2.5, &layout).unwrap();
    let moved = &doc.runoff_areas()[0].points[1];
    assert_eq!(
        (moved.at.fraction, moved.offset_m, moved.height_offset_m),
        (0.55, 25.0, 2.5)
    );
    doc.remove_runoff_point("a1", 1, &layout).unwrap();
    assert_eq!(doc.runoff_areas()[0].points.len(), 2);
}

#[test]
fn edits_that_would_break_a_built_area_are_refused() {
    let (mut doc, layout) = with_trap();
    let before = doc.runoff_areas().to_vec();
    // Past the area's last point, a bad station, out of range, or the last point.
    assert!(
        doc.insert_runoff_point("a1", 5, point("e2", 0.5, 9.0), &layout)
            .is_err()
    );
    assert!(
        doc.move_runoff_point("a1", 0, Station::new("e9", 0.5), 9.0, &layout)
            .is_err()
    );
    assert!(
        doc.move_runoff_point("a1", 0, Station::new("e2", 1.5), 9.0, &layout)
            .is_err()
    );
    assert!(
        doc.move_runoff_point("a1", 7, Station::new("e2", 0.5), 9.0, &layout)
            .is_err()
    );
    assert!(doc.set_runoff_height("a1", 0, 1000.0, &layout).is_err());
    assert!(doc.set_runoff_height("a1", 9, 1.0, &layout).is_err());
    assert!(doc.remove_runoff_point("a1", 9, &layout).is_err());
    // Anchors swapped round make a stretch the wrong way; a point too close to the next.
    assert!(
        doc.set_runoff_anchor("a1", AreaEnd::End, Station::new("e2", 0.1), &layout)
            .is_err()
    );
    assert!(
        doc.move_runoff_point("a1", 0, Station::new("e2", 0.7), 20.0, &layout)
            .is_err()
    );
    // One point left round a hairpin: the curve would cut over the road.
    let error = doc.remove_runoff_point("a1", 0, &layout).unwrap_err();
    assert_eq!(error, refused(&AreaError::CrossesRoad));
    assert_eq!(doc.runoff_areas(), before);
    // An area's last point cannot go.
    let id = doc
        .add_runoff_area(
            SurfaceKind::Sand,
            Side::Left,
            (Station::new("e1", 0.2), Station::new("e1", 0.4)),
            vec![point("e1", 0.3, 8.0)],
            &layout,
        )
        .unwrap();
    assert_eq!(
        doc.remove_runoff_point(&id, 0, &layout),
        Err(refused(&AreaError::PointCount))
    );
}

#[test]
fn an_area_that_already_does_not_build_takes_any_sane_edit() {
    let (mut doc, layout) = with_trap();
    // Break it from outside the editing tools: points on top of each other.
    let mut broken = doc.runoff_areas()[0].clone();
    broken.points[1] = broken.points[0].clone();
    doc.set_runoff_areas(vec![broken]).unwrap();
    assert!(doc.area_builds(&doc.runoff_areas()[0], &layout).is_err());
    // Moving one is allowed even though the area is still not mended by it alone.
    doc.set_runoff_height("a1", 0, 1.0, &layout).unwrap();
    doc.move_runoff_point("a1", 1, Station::new("e2", 0.7), 20.0, &layout)
        .unwrap();
    assert!(doc.area_builds(&doc.runoff_areas()[0], &layout).is_ok());
}

#[test]
fn ids_and_names_count_on_from_the_existing_areas() {
    let (doc, _) = with_trap();
    assert_eq!(next_area_id(doc.runoff_areas()), "a2");
    assert_eq!(next_area_id(&[]), "a1");
    assert_eq!(
        next_area_name(doc.runoff_areas(), SurfaceKind::Sand),
        "Sand 1"
    );
    assert_eq!(no_point(0).to_string(), "the area has no point 1");
    assert!(check_count(&doc.runoff_areas()[0]).is_ok());
}
