//! Unit tests for the parent module.
use serde_json::json;

use super::*;
use crate::editor::{FileMeta, open_file};
use crate::pit::test_support::{ROAD_WIDTH_M, STRAIGHT_M, ids, stadium, stadium_spec};
use crate::surface::RoadSurface;

/// Tolerance for results that go through the curve maths.
const EPS: f64 = 1e-9;

/// A slice with a preset shape on `element`, `fraction` along it.
fn slice(id: &str, element: &str, fraction: f64, preset: ProfilePreset) -> ProfileSlice {
    ProfileSlice {
        id: id.to_owned(),
        at: Station::new(element, fraction),
        shape: ProfileShape::preset(preset),
    }
}

/// The stadium document with the given slices.
fn document(slices: Vec<ProfileSlice>) -> Document {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    doc.slices = slices;
    doc
}

#[test]
fn shapes_know_their_preset_and_mirror_left_to_right() {
    // A preset's shape matches it; camber left mirrored is camber right.
    let left = ProfileShape::preset(ProfilePreset::CamberLeft);
    assert_eq!(left.matching_preset(), Some(ProfilePreset::CamberLeft));
    assert_eq!(
        left.mirrored().matching_preset(),
        Some(ProfilePreset::CamberRight)
    );
    assert_eq!(
        ProfileShape::default().matching_preset(),
        Some(ProfilePreset::Flat)
    );
    // Pivots swap sides; the centre stays.
    let mut pinned = left.clone();
    pinned.pivot = Pivot::LeftEdge;
    assert_eq!(pinned.mirrored().pivot, Pivot::RightEdge);
    pinned.pivot = Pivot::RightEdge;
    assert_eq!(pinned.mirrored().pivot, Pivot::LeftEdge);
    // An edited shape matches no preset.
    let mut custom = left;
    custom.points[0].h = -0.05;
    assert_eq!(custom.matching_preset(), None);
}

#[test]
fn invalid_shapes_are_flat() {
    // A hand-edited file can never break the road.
    let broken = ProfileShape {
        points: vec![ProfilePoint { u: 0.0, h: 0.1 }],
        pivot: Pivot::Centre,
    };
    assert!(!broken.is_valid());
    assert!(broken.columns().is_flat());
}

#[test]
fn slices_resolve_in_lap_order_and_drop_strays() {
    // A slice on a missing element is skipped; two at one place keep the first.
    let layout = stadium();
    let slices = vec![
        slice("v1", "e3", 0.5, ProfilePreset::Crowned),
        slice("v2", "e1", 0.5, ProfilePreset::CamberLeft),
        slice("v3", "e9", 0.5, ProfilePreset::Flat),
        slice("v4", "e1", 0.5, ProfilePreset::Flat),
    ];
    let anchors = resolve_slices(&slices, &ids(), &layout);
    assert_eq!(anchors.len(), 2);
    assert!((anchors[0].s - STRAIGHT_M / 2.0).abs() < EPS);
    assert!((anchors[0].profile.value(-1.0) + 0.04).abs() < EPS);
}

#[test]
fn the_road_surface_puts_the_slices_on_the_baseline() {
    // One crowned slice: crowned everywhere, edges 2% of the half-width down.
    let layout = stadium();
    let doc = document(vec![slice("v1", "e1", 0.5, ProfilePreset::Crowned)]);
    let surface = doc.road_surface(&layout).unwrap();
    let half = ROAD_WIDTH_M / 2.0;
    assert!((surface.height(700.0, half, half, half) + 0.02 * half).abs() < EPS);
    // No slices: the default profile everywhere.
    let mut plain = document(Vec::new());
    assert!(plain.road_surface(&layout).unwrap().profile(10.0).is_flat());
    plain.default_profile = ProfileShape::preset(ProfilePreset::CamberRight);
    let cambered = plain.road_surface(&layout).unwrap();
    assert!((cambered.profile(10.0).value(1.0) + 0.04).abs() < EPS);
    assert_eq!(
        plain.default_profile(),
        &ProfileShape::preset(ProfilePreset::CamberRight)
    );
}

#[test]
fn saving_and_opening_keeps_slices_and_the_default() {
    // Slices and a non-flat default round-trip; a plain track writes neither field.
    let mut doc = document(vec![slice("v1", "e2", 0.25, ProfilePreset::CamberRight)]);
    doc.slices[0].shape.pivot = Pivot::LeftEdge;
    doc.default_profile = ProfileShape::preset(ProfilePreset::Crowned);
    let text = doc.to_file_text("profiled", "2026-12-15T00:00:00Z");
    let back = open_file(&text).unwrap();
    assert_eq!(back.profile_slices(), doc.profile_slices());
    assert_eq!(back.default_profile(), doc.default_profile());
    assert!(!back.meta().scenario_extras.contains_key(PROFILE_FIELD));
    let plain = document(Vec::new()).to_file_text("flat", "2026-12-15T00:00:00Z");
    assert!(!plain.contains(PROFILE_FIELD) && !plain.contains(DEFAULT_PROFILE_FIELD));
}

#[test]
fn unreadable_or_misplaced_slices_stay_as_extras() {
    // A field that doesn't fit this track is kept as read, untouched.
    let ids = ids();
    let flat = json!([{"u": -1, "h": 0}, {"u": 1, "h": 0}]);
    for bad in [
        json!("not a list"),
        json!([{"id": "v1", "element": "e9", "fraction": 0.5, "points": flat}]),
        json!([{"id": "v1", "element": "e1", "fraction": 1.5, "points": flat}]),
        json!([{"id": "v1", "element": "e1", "fraction": 0.5, "points": [{"u": 0, "h": 0}]}]),
    ] {
        let mut extras = Map::new();
        extras.insert(PROFILE_FIELD.to_owned(), bad.clone());
        assert!(take_slices(&mut extras, &ids).is_empty());
        assert_eq!(extras.get(PROFILE_FIELD), Some(&bad));
    }
    // A good field is taken out; a missing pivot is the centre.
    let mut good = Map::new();
    good.insert(
        PROFILE_FIELD.to_owned(),
        json!([{"id": "v1", "element": "e2", "fraction": 0.5, "points": flat}]),
    );
    let slices = take_slices(&mut good, &ids);
    assert_eq!(slices[0].shape.pivot, Pivot::Centre);
    assert!(good.is_empty());
}

#[test]
fn an_unusable_default_profile_stays_an_extra() {
    // Only a shape that builds leaves the extras.
    let mut extras = Map::new();
    let bad = json!({"points": [{"u": -1, "h": 0.5}, {"u": 1, "h": 0}]});
    extras.insert(DEFAULT_PROFILE_FIELD.to_owned(), bad.clone());
    assert_eq!(take_default(&mut extras), ProfileShape::default());
    assert_eq!(extras.get(DEFAULT_PROFILE_FIELD), Some(&bad));
    assert_eq!(take_default(&mut Map::new()), ProfileShape::default());
}
