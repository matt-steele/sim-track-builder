//! Unit tests for opening files that still hold a chicane.

use super::*;
use crate::layout::{TrackSpec, build_layout, default_corner_radius};
use serde_json::json;

/// A save with `elements` as its track and `extra` merged in beside it.
fn save(elements: &[Value], extra: &Value) -> Value {
    let mut save = json!({"format": "stb-track", "version": 2, "track": {"elements": elements}});
    save.as_object_mut()
        .unwrap()
        .extend(extra.as_object().cloned().unwrap_or_default());
    save
}

/// A chicane element as the web app saves it.
fn chicane(id: &str, restriction: f64, direction: &str, length_m: Option<f64>) -> Value {
    let mut v = json!({"id": id, "kind": "chicane", "widthM": 10.0,
        "direction": direction, "restriction": restriction});
    if let Some(l) = length_m {
        v["lengthM"] = json!(l);
    }
    v
}

/// A plain straight element.
fn straight(id: &str) -> Value {
    json!({"id": id, "kind": "straight", "widthM": 10.0, "lengthM": 50.0})
}

/// The track's element list of a save.
fn elements(save: &Value) -> &Vec<Value> {
    save.pointer("/track/elements").unwrap().as_array().unwrap()
}

/// The track a migrated save describes.
fn track_of(save: &Value) -> TrackSpec {
    serde_json::from_value(save["track"].clone()).expect("typed track")
}

#[test]
fn a_medium_chicane_becomes_two_opposite_corners() {
    let mut s = save(
        &[straight("e1"), chicane("e2", 0.5, "left-right", None)],
        &json!({}),
    );
    let remaps = migrate_chicanes(&mut s);
    let list = elements(&s);
    assert_eq!(list.len(), 3);
    assert_eq!(
        (list[1]["id"].as_str(), list[2]["id"].as_str()),
        (Some("e2"), Some("e3"))
    );
    assert_eq!(
        (list[1]["direction"].as_str(), list[2]["direction"].as_str()),
        (Some("left"), Some("right"))
    );
    assert_eq!(list[1]["turnDeg"].as_f64(), Some(45.0));
    // The corner's radius is the chicane's: 2.4 track widths.
    let ElementSpec::Corner(c) = &track_of(&s).elements[1] else {
        panic!("not a corner");
    };
    assert!((default_corner_radius(c) - 24.0).abs() < 1e-6);
    assert_eq!(remaps.len(), 1);
    assert_eq!(remaps[0].parts.len(), 2);
    assert!((remaps[0].parts[0].to - 0.5).abs() < 1e-9);
}

#[test]
fn a_right_left_chicane_turns_right_first() {
    let mut s = save(&[chicane("e1", 0.0, "right-left", None)], &json!({}));
    migrate_chicanes(&mut s);
    let list = elements(&s);
    assert_eq!(
        (list[0]["direction"].as_str(), list[1]["direction"].as_str()),
        (Some("right"), Some("left"))
    );
}

#[test]
fn a_tight_chicane_keeps_its_link_as_a_straight() {
    let mut s = save(&[chicane("e1", 1.0, "left-right", None)], &json!({}));
    let remaps = migrate_chicanes(&mut s);
    let kinds: Vec<_> = elements(&s)
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, ["corner", "straight", "corner"]);
    // The link is 0.63 track widths long.
    assert!((elements(&s)[1]["lengthM"].as_f64().unwrap() - 6.3).abs() < 1e-6);
    assert_eq!(remaps[0].parts.len(), 3);
    assert!((remaps[0].parts[2].to - 1.0).abs() < 1e-9);
}

#[test]
fn the_road_is_the_same_length_and_ends_where_the_chicane_did() {
    for restriction in [0.0, 0.5, 1.0] {
        let mut s = save(
            &[
                straight("e1"),
                chicane("e2", restriction, "left-right", None),
            ],
            &json!({}),
        );
        migrate_chicanes(&mut s);
        let layout = build_layout(&track_of(&s)).expect("builds");
        // 50 m straight, then the chicane at its default length of two arcs and the link.
        let rule = chicane_rule(restriction);
        let want = 50.0
            + (2.0 * rule.radius_widths * rule.turn_deg.to_radians() + rule.link_widths) * 10.0;
        assert!(
            (layout.length_m - want).abs() < 0.05,
            "{restriction}: {} vs {want}",
            layout.length_m
        );
        // Two equal opposite arcs: the heading is back to where it started.
        let end = layout.samples.last().unwrap().pose;
        assert!(end.heading.abs() < 1e-3);
    }
}

#[test]
fn a_set_length_stretches_the_corners_and_a_squeezed_one_is_held_at_its_minimum() {
    let mut long = save(&[chicane("e1", 0.5, "left-right", Some(200.0))], &json!({}));
    migrate_chicanes(&mut long);
    let ElementSpec::Corner(c) = &track_of(&long).elements[0] else {
        panic!("not a corner");
    };
    // 100 m of arc turning 45 degrees: a radius of about 127 m, past the fast end of the
    // slider (60 m), which a corner now keeps (T-147).
    let want = 100.0 / 45.0_f64.to_radians();
    assert!((default_corner_radius(c) - want).abs() < 1e-6);
    let mut short = save(&[chicane("e1", 1.0, "left-right", Some(2.0))], &json!({}));
    migrate_chicanes(&mut short);
    assert!(build_layout(&track_of(&short)).is_ok());
}

#[test]
fn places_on_a_chicane_follow_the_part_that_holds_them() {
    let kerb = json!({"start": {"element": "e2", "fraction": 0.25}, "end": {"element": "e2", "fraction": 0.75}});
    let other = json!({"at": {"element": "e1", "fraction": 0.4}});
    let mut s = save(
        &[straight("e1"), chicane("e2", 0.5, "left-right", None)],
        &json!({"kerbs": [kerb], "elevationPoints": [other]}),
    );
    migrate_chicanes(&mut s);
    let k = &s["kerbs"][0];
    assert_eq!(
        (
            k["start"]["element"].as_str(),
            k["start"]["fraction"].as_f64()
        ),
        (Some("e2"), Some(0.5))
    );
    assert_eq!(
        (k["end"]["element"].as_str(), k["end"]["fraction"].as_f64()),
        (Some("e3"), Some(0.5))
    );
    // A place on another element is left alone.
    assert_eq!(
        s["elevationPoints"][0]["at"],
        json!({"element": "e1", "fraction": 0.4})
    );
}

#[test]
fn the_pit_lane_body_is_converted_too_with_its_own_ids() {
    let pit = json!({"elements": [{"id": "p1", "kind": "straight", "widthM": 8.0},
        {"id": "p2", "kind": "chicane", "widthM": 8.0, "direction": "left-right", "restriction": 0.5}]});
    let mut s = save(&[straight("e1")], &json!({"pitLane": pit}));
    let remaps = migrate_chicanes(&mut s);
    assert!(remaps.is_empty());
    let ids: Vec<_> = s["pitLane"]["elements"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, ["p1", "p2", "p3"]);
}

#[test]
fn a_save_without_chicanes_and_unreadable_chicanes_are_left_alone() {
    let plain = save(&[straight("e1")], &json!({"kerbs": []}));
    let mut copy = plain.clone();
    assert!(migrate_chicanes(&mut copy).is_empty());
    assert_eq!(copy, plain);
    // A chicane that does not read stays, so the layout reader reports it.
    let broken = json!({"id": "e1", "kind": "chicane", "widthM": "wide"});
    let mut s = save(std::slice::from_ref(&broken), &json!({}));
    assert!(migrate_chicanes(&mut s).is_empty());
    assert_eq!(elements(&s)[0], broken);
    // No track at all is fine too.
    let mut empty = json!({});
    assert!(migrate_chicanes(&mut empty).is_empty());
}

#[test]
fn a_new_id_never_reuses_one_that_is_taken() {
    let mut s = save(
        &[chicane("e1", 0.5, "left-right", None), straight("e2")],
        &json!({}),
    );
    migrate_chicanes(&mut s);
    let ids: Vec<_> = elements(&s)
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["e1", "e3", "e2"]);
    // A chicane saved with no id still gets ids of its own.
    let mut bare = save(
        &[
            json!({"kind": "chicane", "widthM": 10.0, "direction": "left-right", "restriction": 0.5}),
        ],
        &json!({}),
    );
    migrate_chicanes(&mut bare);
    let ids: Vec<_> = elements(&bare)
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["e1", "e2"]);
}

#[test]
fn locating_a_place_covers_the_ends_and_an_empty_part() {
    let remap = ChicaneRemap {
        old_id: "e1".into(),
        parts: vec![
            ChicanePart {
                id: "a".into(),
                from: 0.0,
                to: 0.0,
            },
            ChicanePart {
                id: "b".into(),
                from: 0.0,
                to: 1.0,
            },
        ],
    };
    assert_eq!(remap.locate(0.0), ("a", 0.0));
    assert_eq!(remap.locate(0.5), ("b", 0.5));
    assert_eq!(remap.locate(2.0).0, "b");
}
