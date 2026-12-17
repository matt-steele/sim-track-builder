//! Tests for the drivable areas.

use super::*;
use crate::export::intermediate::test_support::rich;

#[test]
fn every_area_has_its_boundary_points_on_the_road_and_a_solved_boundary() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = areas(&b.editor, &laps, &b.detail).expect("areas");
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.runoff_areas().len());
    assert!(!out.is_empty());
    for (json, area) in out.iter().zip(doc.runoff_areas()) {
        // Step 1: the author's points are all there, each placed in the world.
        let outline = json["outline"].as_array().unwrap();
        assert_eq!(outline.len(), area.points.len());
        assert!(
            outline
                .iter()
                .all(|p| p["p"].as_array().unwrap().len() == 3)
        );
        // Step 2: the solved boundary runs from the seam to the outer curve.
        let solved = &json["resolved"];
        assert!(solved["seam"].as_array().unwrap().len() >= 2);
        assert!(solved["outer"].as_array().unwrap().len() >= 2);
    }
}

#[test]
fn a_boundary_point_lies_beyond_the_road_edge_on_the_areas_side() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let area = &b.editor.document().runoff_areas()[0];
    let point = &area.points[0];
    let json = outline_point(area, point, &laps, &b.detail.road).expect("point");
    // Step 1: the point is at least the road's half width from the centre.
    let s = laps.station_s(&point.at).unwrap();
    let frame = b.detail.road.sample_at(s);
    let p: Vec<f64> = json["p"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let apart = ((p[0] - frame.position.x).powi(2) + (p[2] - frame.position.z).powi(2)).sqrt();
    let half = frame.half_width_left.min(frame.half_width_right);
    assert!(
        apart + 1e-3 >= half + point.offset_m.min(0.0),
        "{apart} vs {half}"
    );
    // Step 2: the offsets are kept as the author gave them.
    assert_eq!(json["offsetM"], point.offset_m);
}

#[test]
fn rings_swap_plan_y_for_minus_z() {
    let ring = ring(&[GroundVertex {
        x: 1.0,
        y: 5.0,
        height_m: 2.0,
    }]);
    assert_eq!(ring, vec![serde_json::json!([1.0, 2.0, -5.0])]);
}
