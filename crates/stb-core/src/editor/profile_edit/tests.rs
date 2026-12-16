//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium, stadium_spec};

/// The stadium document with one slice `v1` at e1's middle (flat, from the default).
fn with_slice() -> (Document, Layout) {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let layout = stadium();
    let id = doc
        .add_profile_slice(Station::new("e1", 0.5), &layout)
        .unwrap();
    assert_eq!(id, "v1");
    (doc, layout)
}

/// The text of a refused edit.
fn refusal<T: std::fmt::Debug>(result: Result<T, EditError>) -> String {
    result.unwrap_err().to_string()
}

/// The points of slice 0.
fn points(doc: &Document) -> &[ProfilePoint] {
    &doc.profile_slices()[0].shape.points
}

#[test]
fn new_slices_start_from_the_default_profile_and_get_fresh_ids() {
    // Whatever shape the slice before it has, a new slice takes the default.
    let (mut doc, layout) = with_slice();
    assert_eq!(doc.profile_slices()[0].shape, ProfileShape::default());
    doc.set_profile_preset("v1", ProfilePreset::CamberLeft)
        .unwrap();
    let id = doc
        .add_profile_slice(Station::new("e3", 0.5), &layout)
        .unwrap();
    assert_eq!(id, "v2");
    assert_eq!(doc.profile_slices()[1].shape, ProfileShape::default());
    // A changed default is what new slices take.
    doc.set_default_profile(ProfilePreset::Crowned);
    let third = doc
        .add_profile_slice(Station::new("e1", 0.1), &layout)
        .unwrap();
    assert_eq!(
        doc.profile_slices()[2].shape.matching_preset(),
        Some(ProfilePreset::Crowned)
    );
    doc.remove_profile_slice(&third).unwrap();
    doc.remove_profile_slice("v1").unwrap();
    assert_eq!(doc.next_slice_id(), "v3");
}

#[test]
fn places_must_be_on_the_track_and_apart() {
    // Off the element, unknown element, or within a metre of another slice.
    let (mut doc, layout) = with_slice();
    assert!(refusal(doc.add_profile_slice(Station::new("e1", 1.5), &layout)).contains("not on"));
    assert!(refusal(doc.add_profile_slice(Station::new("e9", 0.5), &layout)).contains("not on"));
    assert!(refusal(doc.add_profile_slice(Station::new("e1", 0.501), &layout)).contains("apart"));
    // Moving a slice onto itself is fine; onto another is not.
    doc.move_profile_slice("v1", Station::new("e1", 0.502), &layout)
        .unwrap();
    doc.add_profile_slice(Station::new("e2", 0.5), &layout)
        .unwrap();
    assert!(
        refusal(doc.move_profile_slice("v1", Station::new("e2", 0.5), &layout)).contains("apart")
    );
    assert!(refusal(doc.move_profile_slice("v9", Station::new("e2", 0.1), &layout)).contains("v9"));
}

#[test]
fn presets_and_pivots_change_one_slice() {
    // A preset replaces the points and keeps the pivot.
    let (mut doc, _) = with_slice();
    doc.set_profile_pivot("v1", Pivot::RightEdge).unwrap();
    doc.set_profile_preset("v1", ProfilePreset::CamberRight)
        .unwrap();
    let shape = &doc.profile_slices()[0].shape;
    assert_eq!(shape.pivot, Pivot::RightEdge);
    assert_eq!(shape.matching_preset(), Some(ProfilePreset::CamberRight));
    assert!(refusal(doc.set_profile_pivot("v9", Pivot::Centre)).contains("v9"));
    assert!(refusal(doc.set_profile_preset("v9", ProfilePreset::Flat)).contains("v9"));
    assert!(refusal(doc.remove_profile_slice("v9")).contains("v9"));
    // The default profile is a preset at the centre.
    doc.set_default_profile(ProfilePreset::Crowned);
    assert_eq!(
        doc.default_profile(),
        &ProfileShape::preset(ProfilePreset::Crowned)
    );
}

#[test]
fn point_drags_are_kept_in_range_and_edges_stay_on_the_edges() {
    // Flat preset: points at -1, 0 and +1.
    let (mut doc, _) = with_slice();
    doc.set_profile_point("v1", 1, 0.99, 0.5).unwrap();
    assert_eq!(points(&doc)[1].u, 1.0 - MIN_POINT_SPACING_U);
    assert_eq!(points(&doc)[1].h, MAX_PROFILE_HEIGHT);
    doc.set_profile_point("v1", 0, 0.3, -0.03).unwrap();
    assert_eq!(points(&doc)[0], ProfilePoint { u: -1.0, h: -0.03 });
    doc.set_profile_point("v1", 2, -0.3, 0.01).unwrap();
    assert_eq!(points(&doc)[2], ProfilePoint { u: 1.0, h: 0.01 });
    assert!(doc.set_profile_point("v1", 3, 0.0, 0.0).is_err());
    assert!(doc.set_profile_point("v1", 1, f64::NAN, 0.0).is_err());
    assert!(refusal(doc.set_profile_point("v9", 1, 0.0, 0.0)).contains("v9"));
}

#[test]
fn adding_a_point_keeps_the_shape_and_edges_cannot_be_removed() {
    // A camber has two points; a new one lands on the straight line between them.
    let (mut doc, _) = with_slice();
    doc.set_profile_preset("v1", ProfilePreset::CamberRight)
        .unwrap();
    doc.set_profile_pivot("v1", Pivot::LeftEdge).unwrap();
    let index = doc.add_profile_point("v1", 0.5).unwrap();
    assert_eq!(index, 1);
    assert!((points(&doc)[1].h + 0.02).abs() < 1e-12);
    // Off the road or crowding a point is refused.
    for u in [-1.0, 1.2, 0.52] {
        assert!(refusal(doc.add_profile_point("v1", u)).contains("not too near"));
    }
    assert!(refusal(doc.add_profile_point("v9", 0.0)).contains("v9"));
    // The inner point can go; the edge points cannot.
    assert!(doc.remove_profile_point("v1", 0).is_err());
    assert!(doc.remove_profile_point("v1", 2).is_err());
    doc.remove_profile_point("v1", 1).unwrap();
    assert_eq!(points(&doc).len(), 2);
    assert!(refusal(doc.remove_profile_point("v9", 1)).contains("v9"));
}

#[test]
fn removing_an_element_drops_its_slices_and_reversing_mirrors_them() {
    // Slices on a removed element go with it.
    let (mut doc, layout) = with_slice();
    doc.add_profile_slice(Station::new("e3", 0.25), &layout)
        .unwrap();
    doc.set_profile_preset("v2", ProfilePreset::CamberLeft)
        .unwrap();
    doc.set_default_profile(ProfilePreset::CamberLeft);
    doc.remove(0).unwrap();
    assert_eq!(doc.profile_slices().len(), 1);
    // Reversing keeps each slice's spot and mirrors every shape.
    doc.reverse_slices();
    let v2 = &doc.profile_slices()[0];
    assert_eq!(v2.at.fraction, 0.75);
    assert_eq!(v2.shape.matching_preset(), Some(ProfilePreset::CamberRight));
    assert_eq!(
        doc.default_profile().matching_preset(),
        Some(ProfilePreset::CamberRight)
    );
}

#[test]
fn open_sections_measure_gaps_and_copy_shapes_without_wrapping() {
    // On an open section the slice before the first one is none: it takes the default.
    let mut spec = stadium_spec();
    spec.closed = false;
    let layout = crate::layout::build_layout(&spec).unwrap();
    let mut doc = Document::from_track(spec, ids(), FileMeta::default());
    doc.set_default_profile(ProfilePreset::Crowned);
    let late = doc
        .add_profile_slice(Station::new("e3", 0.5), &layout)
        .unwrap();
    doc.set_profile_preset(&late, ProfilePreset::CamberLeft)
        .unwrap();
    doc.add_profile_slice(Station::new("e1", 0.5), &layout)
        .unwrap();
    assert_eq!(
        doc.profile_slices()[1].shape.matching_preset(),
        Some(ProfilePreset::Crowned)
    );
    assert!(refusal(doc.add_profile_slice(Station::new("e1", 0.5005), &layout)).contains("apart"));
}

#[test]
fn a_pasted_shape_replaces_points_and_pivot_and_must_build() {
    // The copy keeps the pivot; a shape that does not build is refused unchanged.
    let (mut doc, layout) = with_slice();
    doc.add_profile_slice(Station::new("e3", 0.5), &layout)
        .unwrap();
    doc.set_profile_preset("v1", ProfilePreset::CamberLeft)
        .unwrap();
    doc.set_profile_pivot("v1", Pivot::LeftEdge).unwrap();
    let shape = doc.profile_slices()[0].shape.clone();
    doc.set_profile_shape("v2", shape.clone()).unwrap();
    assert_eq!(doc.profile_slices()[1].shape, shape);
    let broken = ProfileShape {
        points: vec![],
        pivot: Pivot::Centre,
    };
    assert!(refusal(doc.set_profile_shape("v2", broken)).contains("not valid"));
    assert_eq!(doc.profile_slices()[1].shape, shape);
    assert!(refusal(doc.set_profile_shape("v9", shape)).contains("no profile slice"));
}

#[test]
fn a_slice_is_duplicated_with_its_shape_and_refuses_bad_places() {
    // The copy has a fresh id and the source's shape; unknown ids and crowded places fail.
    let (mut doc, layout) = with_slice();
    doc.set_profile_preset("v1", ProfilePreset::CamberRight)
        .unwrap();
    let id = doc
        .duplicate_profile_slice("v1", Station::new("e3", 0.5), &layout)
        .unwrap();
    assert_eq!(id, "v2");
    assert_eq!(doc.profile_slices()[1].shape, doc.profile_slices()[0].shape);
    assert!(
        doc.duplicate_profile_slice("v9", Station::new("e3", 0.1), &layout)
            .is_err()
    );
    assert!(
        doc.duplicate_profile_slice("v1", Station::new("e1", 0.5), &layout)
            .is_err()
    );
}
