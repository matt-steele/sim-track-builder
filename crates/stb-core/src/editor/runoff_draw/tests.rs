//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::layout::{build_layout, offset_point};
use crate::pit::test_support::{ids, stadium_spec};

/// The stadium document and its layout, with no areas.
fn stadium() -> (Document, Layout) {
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    (doc, layout)
}

/// Half the road width at 150 m.
fn half(layout: &Layout) -> f64 {
    layout.track_at(150.0).half_width
}

/// The map point `out_m` beyond the left edge at `along` metres.
fn left(layout: &Layout, along: f64, out_m: f64) -> PlanPoint {
    let pose = layout.track_at(along).pose;
    offset_point(&pose, half(layout) + out_m)
}

/// A curve beside the left edge: out 8 m, from 100 m along to 200 m along.
fn curve(layout: &Layout, out_m: f64) -> Vec<PlanPoint> {
    [100.0, 130.0, 160.0, 200.0]
        .iter()
        .map(|&s| left(layout, s, out_m))
        .collect()
}

#[test]
fn a_curve_beside_the_track_makes_an_area_joined_to_the_edge() {
    let (mut doc, layout) = stadium();
    let id = doc
        .add_runoff_curve(SurfaceKind::Gravel, &curve(&layout, 8.0), &layout)
        .unwrap();
    let area = &doc.runoff_areas()[0];
    assert_eq!((area.id.as_str(), area.side), (id.as_str(), Side::Left));
    // Every click is an editable point; the ends drop to the edge at the end clicks.
    assert_eq!(area.points.len(), 4);
    assert!(area.points.iter().all(|p| (p.offset_m - 8.0).abs() < 0.1));
    let anchor_s = |s: &crate::layout::Station| crate::layout::station_s(s, doc.ids(), &layout);
    assert!((anchor_s(&area.start).unwrap() - 100.0).abs() < 0.3);
    assert!((anchor_s(&area.end).unwrap() - 200.0).abs() < 0.3);
}

#[test]
fn drawing_the_curve_backwards_makes_the_same_area() {
    let (mut a, layout) = stadium();
    let (mut b, _) = stadium();
    let mut backwards = curve(&layout, 8.0);
    backwards.reverse();
    a.add_runoff_curve(SurfaceKind::Grass, &curve(&layout, 8.0), &layout)
        .unwrap();
    b.add_runoff_curve(SurfaceKind::Grass, &backwards, &layout)
        .unwrap();
    assert_eq!(a.runoff_areas(), b.runoff_areas());
}

#[test]
fn an_end_near_an_areas_outer_edge_joins_it_and_goes_under_it() {
    let (mut doc, layout) = stadium();
    // Tarmac first: a 6 m band along the straight.
    let a1 = doc
        .add_runoff_band(
            SurfaceKind::Asphalt,
            Side::Left,
            (
                crate::layout::station_at(100.0, doc.ids(), &layout).unwrap(),
                crate::layout::station_at(200.0, doc.ids(), &layout).unwrap(),
            ),
            6.0,
            &layout,
        )
        .unwrap();
    // Then gravel drawn from 12 m out, coming in to 7 m out (1 m past the tarmac's edge).
    let gravel = [
        left(&layout, 110.0, 7.0),
        left(&layout, 130.0, 14.0),
        left(&layout, 170.0, 14.0),
        left(&layout, 190.0, 7.0),
    ];
    let a2 = doc
        .add_runoff_curve(SurfaceKind::Gravel, &gravel, &layout)
        .unwrap();
    let new = doc.runoff_areas().iter().find(|a| a.id == a2).unwrap();
    // Both ends joined the tarmac's outer edge, so each adds a point there.
    assert_eq!(new.points.len(), 6);
    let tarmac = doc.runoff_areas().iter().find(|a| a.id == a1).unwrap();
    assert!(new.layer < tarmac.layer, "{} {}", new.layer, tarmac.layer);
    assert!((new.points[0].offset_m - 6.0).abs() < 1.5);
}

#[test]
fn too_few_or_too_many_points_are_refused() {
    let (mut doc, layout) = stadium();
    let one = [left(&layout, 100.0, 8.0), left(&layout, 100.2, 8.0)];
    assert!(
        doc.add_runoff_curve(SurfaceKind::Sand, &one, &layout)
            .is_err()
    );
    let many: Vec<PlanPoint> = (0..70)
        .map(|k| left(&layout, 20.0 + f64::from(k) * 3.0, 8.0))
        .collect();
    assert!(
        doc.add_runoff_curve(SurfaceKind::Sand, &many, &layout)
            .is_err()
    );
    assert!(doc.runoff_areas().is_empty());
}

#[test]
fn the_editor_adds_a_curve_as_one_undo_step() {
    let mut editor = Editor::default();
    let (doc, layout) = stadium();
    editor.open(doc, 0).unwrap();
    editor
        .add_runoff_curve(SurfaceKind::Gravel, &curve(&layout, 8.0), 10)
        .unwrap();
    assert_eq!(editor.document().runoff_areas().len(), 1);
    assert!(editor.undo());
    assert!(editor.document().runoff_areas().is_empty());
}

#[test]
fn on_an_open_section_a_backwards_curve_is_reversed() {
    let mut spec = stadium_spec();
    spec.closed = false;
    let mut doc = Document::from_track(spec, ids(), FileMeta::default());
    let layout = build_layout(doc.track()).unwrap();
    let mut backwards = curve(&layout, 8.0);
    backwards.reverse();
    doc.add_runoff_curve(SurfaceKind::Sand, &backwards, &layout)
        .unwrap();
    let area = &doc.runoff_areas()[0];
    let along =
        |st: &crate::layout::Station| crate::layout::station_s(st, doc.ids(), &layout).unwrap();
    assert!(along(&area.start) < along(&area.end));
}

#[test]
fn the_nearer_of_two_areas_edges_is_joined() {
    let (mut doc, layout) = stadium();
    let band = |doc: &mut Document, width: f64, kind: SurfaceKind| {
        let at = |s| crate::layout::station_at(s, doc.ids(), &layout).unwrap();
        doc.add_runoff_band(kind, Side::Left, (at(100.0), at(200.0)), width, &layout)
            .unwrap()
    };
    let narrow = band(&mut doc, 4.0, SurfaceKind::Asphalt);
    let wide = band(&mut doc, 10.0, SurfaceKind::Grass);
    // Ends 6 m out lie on the wide band's edge side: its edge is nearer than the narrow one's.
    let gravel = [
        left(&layout, 110.0, 11.0),
        left(&layout, 130.0, 20.0),
        left(&layout, 170.0, 20.0),
        left(&layout, 190.0, 11.0),
    ];
    let id = doc
        .add_runoff_curve(SurfaceKind::Gravel, &gravel, &layout)
        .unwrap();
    let layer = |i: &str| doc.runoff_areas().iter().find(|a| a.id == i).unwrap().layer;
    assert!(layer(&id) < layer(&wide), "under the wide band");
    assert!(layer(&narrow) < layer(&wide));
    let new = doc.runoff_areas().iter().find(|a| a.id == id).unwrap();
    assert!((new.points[0].offset_m - 10.0).abs() < 1.5);
}
