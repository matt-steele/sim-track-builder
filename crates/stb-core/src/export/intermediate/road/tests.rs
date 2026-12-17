//! Tests for the centreline samples and elements.

use super::*;
use crate::export::intermediate::test_support::rich;

#[test]
fn there_is_one_sample_per_exported_frame_in_driving_order() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = samples(&b.detail.road, &laps);
    // Step 1: one per frame.
    assert_eq!(out.len(), b.detail.road.frames().len());
    // Step 2: distances rise from the start line.
    let s: Vec<f64> = out.iter().map(|v| v["s"].as_f64().unwrap()).collect();
    assert!(s[0].abs() < 1e-9);
    assert!(s.windows(2).all(|w| w[1] > w[0]));
}

#[test]
fn a_sample_has_unit_directions_widths_and_its_element() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let first = &samples(&b.detail.road, &laps)[0];
    // Step 1: forward and side are unit vectors.
    for key in ["forward", "side"] {
        let v: Vec<f64> = first[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_f64().unwrap())
            .collect();
        let length = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        assert!((length - 1.0).abs() < 1e-4, "{key}");
    }
    // Step 2: the road has width and sits on an element of the layout.
    assert!(first["halfWidthLeft"].as_f64().unwrap() > 0.0);
    assert!(first["halfWidthRight"].as_f64().unwrap() > 0.0);
    let id = first["element"].as_str().unwrap();
    assert!(b.editor.document().ids().iter().any(|e| e == id));
}

#[test]
fn a_profiled_road_writes_25_columns_from_the_right_edge_to_the_left() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = samples(&b.detail.road, &laps);
    // The Cholla fixture has profile slices, so some samples carry a profile.
    let with = out
        .iter()
        .find(|s| s.get("profile").is_some())
        .expect("a profiled sample");
    let columns = with["profile"].as_array().unwrap();
    assert_eq!(columns.len(), crate::surface::PROFILE_COLUMNS);
    assert_eq!(columns[0]["u"], -1.0);
    assert_eq!(columns[columns.len() - 1]["u"], 1.0);
    // A flat sample has none.
    assert!(out.iter().any(|s| s.get("profile").is_none()));
}

#[test]
fn elements_carry_their_resolved_length_range_and_names() {
    let b = rich();
    let laps = Laps::new(&b.editor, &b.detail.road);
    let out = elements(&b.editor, &laps);
    let doc = b.editor.document();
    assert_eq!(out.len(), doc.ids().len());
    // Step 1: kinds are the contract's, and corners say which way they turn.
    for e in &out {
        let kind = e["kind"].as_str().unwrap();
        assert!(["straight", "corner"].contains(&kind));
        assert_eq!(kind == "corner", e.get("turnDeg").is_some());
        assert!(e["lengthM"].as_f64().unwrap() > 0.0);
        assert_eq!(e["sRange"].as_array().unwrap().len(), 2);
    }
    // Step 2: a named corner keeps its name.
    assert!(out.iter().any(|e| e.get("name").is_some()));
}
