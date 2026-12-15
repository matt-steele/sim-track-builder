//! Unit tests for the parent module.
use serde_json::json;

use super::*;

/// A gravel trap with two points, as in the design's JSON.
pub(crate) fn trap() -> RunoffArea {
    RunoffArea {
        id: "a2".to_owned(),
        name: "Gravel trap 1".to_owned(),
        surface: SurfaceKind::Gravel,
        layer: 1,
        road: RoadRef::Track,
        side: Side::Left,
        start: Station::new("c2", 0.05),
        end: Station::new("s3", 0.3),
        points: vec![
            BoundaryPoint {
                at: Station::new("c2", 0.3),
                offset_m: 38.5,
                height_offset_m: 0.0,
            },
            BoundaryPoint {
                at: Station::new("c2", 0.8),
                offset_m: 20.0,
                height_offset_m: 1.5,
            },
        ],
    }
}

#[test]
fn saves_in_the_designs_json_shape() {
    // camelCase fields, lowercase kinds, nested stations.
    let value = serde_json::to_value(trap()).unwrap();
    assert_eq!(value["surface"], json!("gravel"));
    assert_eq!(value["road"], json!("track"));
    assert_eq!(value["side"], json!("left"));
    assert_eq!(value["start"], json!({ "element": "c2", "fraction": 0.05 }));
    assert_eq!(value["points"][0]["offsetM"], json!(38.5));
    assert_eq!(value["points"][1]["heightOffsetM"], json!(1.5));
    let back: RunoffArea = serde_json::from_value(value).unwrap();
    assert_eq!(back, trap());
}

#[test]
fn surface_kinds_read_by_name() {
    // Every kind is listed once and reads back from its name.
    assert_eq!(SurfaceKind::ALL.len(), 4);
    for kind in SurfaceKind::ALL {
        let name = serde_json::to_value(kind).unwrap();
        assert_eq!(serde_json::from_value::<SurfaceKind>(name).unwrap(), kind);
    }
    assert!(serde_json::from_value::<RoadRef>(json!("pit")).is_err());
}

#[test]
fn stations_lists_the_anchors_then_the_points() {
    let area = trap();
    let elements: Vec<(&str, f64)> = area
        .stations()
        .map(|s| (s.element.as_str(), s.fraction))
        .collect();
    assert_eq!(
        elements,
        vec![("c2", 0.05), ("s3", 0.3), ("c2", 0.3), ("c2", 0.8)]
    );
}

#[test]
fn reversing_keeps_the_area_on_the_ground() {
    // Ends swap and are measured from the other end; the side flips; points run backwards.
    let area = trap();
    let back = area.reversed();
    assert_eq!(back.side, Side::Right);
    assert_eq!(back.start, Station::new("s3", 0.7));
    assert_eq!(back.end, Station::new("c2", 0.95));
    assert_eq!(back.points[0].at.element, "c2");
    assert!((back.points[0].at.fraction - 0.2).abs() < 1e-12);
    assert_eq!(back.points[0].height_offset_m, 1.5);
    assert_eq!(back.points[1].offset_m, 38.5);
    // Twice is the original (up to rounding of the fractions).
    let twice = back.reversed();
    assert_eq!(twice.side, area.side);
    assert!((twice.points[0].at.fraction - 0.3).abs() < 1e-12);
    assert_eq!(twice.start.element, area.start.element);
}

#[test]
fn surface_kinds_have_save_names_and_labels() {
    // Every kind reads back from the name it saves as, which matches serde's.
    for kind in SurfaceKind::ALL {
        assert_eq!(SurfaceKind::from_name(kind.name()), Some(kind));
        assert_eq!(serde_json::to_value(kind).unwrap(), json!(kind.name()));
        assert!(!kind.label().is_empty());
    }
    assert_eq!(SurfaceKind::Gravel.label(), "Gravel trap");
    assert_eq!(SurfaceKind::from_name("lava"), None);
}
