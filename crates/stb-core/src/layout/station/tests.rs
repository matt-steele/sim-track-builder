//! Unit tests for stations.

use super::*;
use crate::editor::{ElementKind, new_element};
use crate::layout::{TrackSpec, build_layout};

/// A layout of a straight, a corner and a straight, with ids `a`, `b`, `c`.
fn three() -> (Layout, Vec<String>) {
    let kinds = [
        ElementKind::Straight,
        ElementKind::Corner,
        ElementKind::Straight,
    ];
    let spec = TrackSpec {
        elements: kinds.map(|k| new_element(k, 10.0)).to_vec(),
        ..TrackSpec::default()
    };
    let ids = ["a", "b", "c"].map(str::to_owned).to_vec();
    (build_layout(&spec).unwrap(), ids)
}

#[test]
fn stations_and_distances_round_trip() {
    let (layout, ids) = three();
    let station = Station::new("b", 0.5);
    let s = station_s(&station, &ids, &layout).unwrap();
    let expected = layout.element_starts[1] + 0.5 * layout.element_length_m(1);
    assert!((s - expected).abs() < 1e-9);
    let back = station_at(s, &ids, &layout).unwrap();
    assert_eq!(back.element, "b");
    assert!((back.fraction - 0.5).abs() < 1e-9);
}

#[test]
fn unknown_ids_and_mismatched_lists_give_none() {
    let (layout, ids) = three();
    assert!(station_s(&Station::new("z", 0.0), &ids, &layout).is_none());
    assert!(
        station_s(
            &Station::new("c", 0.0),
            &ids[..2],
            &Layout {
                element_starts: vec![0.0],
                ..layout.clone()
            }
        )
        .is_none()
    );
    assert!(station_at(1.0, &ids[..1], &layout).is_none());
    assert!(
        station_at(
            1.0,
            &[],
            &Layout {
                element_starts: Vec::new(),
                ..layout
            }
        )
        .is_none()
    );
}

#[test]
fn distances_past_the_ends_clamp_to_the_first_and_last_element() {
    let (layout, ids) = three();
    let start = station_at(-5.0, &ids, &layout).unwrap();
    assert_eq!((start.element.as_str(), start.fraction), ("a", 0.0));
    let end = station_at(layout.length_m + 5.0, &ids, &layout).unwrap();
    assert_eq!((end.element.as_str(), end.fraction), ("c", 1.0));
}

#[test]
fn a_zero_length_element_reads_as_its_start() {
    let (mut layout, ids) = three();
    layout.element_starts[2] = layout.length_m;
    let station = station_at(layout.length_m, &ids, &layout).unwrap();
    assert_eq!((station.element.as_str(), station.fraction), ("c", 0.0));
}
