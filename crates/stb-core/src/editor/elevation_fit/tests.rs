//! Unit tests for the parent module.
use super::*;
use crate::editor::FileMeta;
use crate::pit::test_support::{ids, stadium_spec};
use crate::surface::RoadSurface;

/// An editor holding the stadium with a 15 m hill built over the middle of its first straight.
fn hilly() -> Editor {
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut editor = Editor::default();
    editor.open(doc.clone(), 0).unwrap();
    let pose = editor.layout().track_at(200.0).pose;
    doc.add_terrain_point(pose.x, -pose.y, 15.0, 150.0).unwrap();
    editor.open(doc, 1).unwrap();
    editor
}

/// A spec that lets the road follow the hill closely.
fn spec() -> FitSpec {
    FitSpec {
        band_m: 0.2,
        max_grade: 0.5,
        ..FitSpec::default()
    }
}

#[test]
fn fit_makes_automatic_points_that_follow_the_ground() {
    // The road's centre ends within the band of the ground along the whole lap.
    let mut editor = hilly();
    let outcome = editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    assert!(outcome.created >= 4);
    assert_eq!(outcome.manual, 0);
    let points = editor.document().elevation_points();
    assert_eq!(points.len(), outcome.created);
    assert!(
        points
            .iter()
            .all(|p| p.auto && p.linked && p.left_m == p.right_m)
    );
    let baseline = editor.elevation_baseline().unwrap();
    let doc = editor.document();
    let land = Landform::with_curves(doc.terrain_points(), doc.terrain_curves());
    for i in 0..100 {
        let s = f64::from(i) * editor.layout().length_m / 100.0;
        let pose = editor.layout().track_at(s).pose;
        let ground = land.height_at((pose.x, pose.y));
        let road = baseline.section(s).left_m;
        assert!(
            (road - ground).abs() < 0.5,
            "s {s}: road {road} ground {ground}"
        );
    }
}

#[test]
fn fit_is_one_undo_step() {
    let mut editor = hilly();
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    assert!(editor.undo());
    assert!(editor.document().elevation_points().is_empty());
}

#[test]
fn a_refit_replaces_its_own_points_and_keeps_the_users() {
    let mut editor = hilly();
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    // Editing a fitted point makes it the user's.
    let id = editor.document().elevation_points()[0].id.clone();
    editor
        .set_elevation_height(&id, crate::editor::Edge::Both, 9.0, 3)
        .unwrap();
    let again = editor.fit_to_terrain(&spec(), None, false, 10_000).unwrap();
    assert_eq!(again.manual, 1);
    let kept = editor
        .document()
        .elevation_points()
        .iter()
        .find(|p| p.id == id)
        .unwrap();
    assert!(!kept.auto && kept.height_m() == 9.0);
    assert_eq!(
        editor.document().elevation_points().len(),
        again.created + 1
    );
}

#[test]
fn replace_all_drops_the_users_points_too() {
    let mut editor = hilly();
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    let first = editor.document().elevation_points()[0].id.clone();
    editor
        .set_elevation_height(&first, crate::editor::Edge::Both, 9.0, 3)
        .unwrap();
    let outcome = editor.fit_to_terrain(&spec(), None, true, 10_000).unwrap();
    assert_eq!(outcome.manual, 0);
    assert!(editor.document().elevation_points().iter().all(|p| p.auto));
}

#[test]
fn editing_a_fitted_point_makes_it_the_users() {
    let mut editor = hilly();
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    let ids: Vec<String> = editor
        .document()
        .elevation_points()
        .iter()
        .map(|p| p.id.clone())
        .collect();
    editor
        .set_elevation_height(&ids[0], crate::editor::Edge::Both, 1.0, 3)
        .unwrap();
    editor.set_elevation_linked(&ids[1], false, 4).unwrap();
    let at = crate::layout::Station::new("e3", 0.1234);
    editor.move_elevation_point(&ids[2], at, 5).unwrap();
    let points = editor.document().elevation_points();
    assert!(points.iter().take(3).all(|p| !p.auto));
    assert!(points.iter().skip(3).all(|p| p.auto));
}

#[test]
fn a_bad_setting_changes_nothing() {
    let mut editor = hilly();
    let bad = FitSpec {
        band_m: -1.0,
        ..FitSpec::default()
    };
    assert!(editor.fit_to_terrain(&bad, None, false, 2).is_err());
    assert!(editor.document().elevation_points().is_empty());
}

#[test]
fn the_auto_flag_is_saved_only_when_set() {
    let mut editor = hilly();
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    let json = serde_json::to_value(&editor.document().elevation_points()[0]).unwrap();
    assert_eq!(json["auto"], true);
    let plain = crate::editor::ElevationPoint {
        auto: false,
        ..editor.document().elevation_points()[0].clone()
    };
    assert!(serde_json::to_value(plain).unwrap().get("auto").is_none());
}

#[test]
fn ground_along_samples_evenly_over_flat_ground() {
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    let heights = editor.document().ground_along(editor.layout(), 5, 10.0);
    assert_eq!(heights, vec![0.0; 5]);
}

#[test]
fn a_fit_turns_on_the_default_land_shape_once() {
    let mut editor = hilly();
    assert!(editor.document().land_shape().is_none());
    editor.fit_to_terrain(&spec(), None, false, 2).unwrap();
    assert_eq!(editor.document().land_shape(), Some(SeamShape::default()));
    // A later refit keeps a shape the user set.
    let mine = SeamShape {
        hold_m: 3.0,
        falloff_m: 4.0,
    };
    editor.set_land_shape(Some(mine), 3).unwrap();
    editor.fit_to_terrain(&spec(), None, false, 10_000).unwrap();
    assert_eq!(editor.document().land_shape(), Some(mine));
}

#[test]
fn a_shape_given_to_the_fit_becomes_the_default() {
    let mut editor = hilly();
    let mine = SeamShape {
        hold_m: 12.0,
        falloff_m: 3.0,
    };
    editor
        .fit_to_terrain(&spec(), Some(mine), false, 2)
        .unwrap();
    assert_eq!(editor.document().land_shape(), Some(mine));
    let bad = SeamShape {
        hold_m: -1.0,
        falloff_m: 3.0,
    };
    assert!(editor.fit_to_terrain(&spec(), Some(bad), false, 3).is_err());
}

#[test]
fn a_fit_reports_where_the_road_is_steeper_than_the_validator_allows() {
    // A 15 m hill over 150 m radius is gentle: no report. A 60 m hill is steeper than 20 %
    // at the fit's own 50 % grade limit, so the report names the stretch.
    let mut gentle = hilly();
    assert!(
        gentle
            .fit_to_terrain(&spec(), None, false, 2)
            .unwrap()
            .steep
            .is_empty()
    );
    let mut sheer = Editor::default();
    let mut base = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    let mut probe = Editor::default();
    probe.open(base.clone(), 0).unwrap();
    let pose = probe.layout().track_at(200.0).pose;
    base.add_terrain_point(pose.x, -pose.y, 60.0, 90.0).unwrap();
    sheer.open(base, 1).unwrap();
    let steep = FitSpec {
        max_grade: 0.5,
        ..spec()
    };
    let outcome = sheer.fit_to_terrain(&steep, None, false, 2).unwrap();
    assert!(!outcome.steep.is_empty());
    assert!(
        outcome
            .steep
            .iter()
            .all(|s| s.max_grade > REPORT_GRADE && s.end_s > s.start_s)
    );
}

#[test]
fn a_refused_fit_becomes_a_bad_field_that_says_why() {
    let error = EditError::from(FitError::BadSamples);
    assert_eq!(error, EditError::BadField(FitError::BadSamples.to_string()));
    assert!(error.to_string().contains("ground"));
    let curve = EditError::from(CurveError::Duplicate);
    assert_eq!(
        curve,
        EditError::BadField(CurveError::Duplicate.to_string())
    );
}

#[test]
fn lap_gap_goes_the_short_way_round_a_circuit_only() {
    let editor = hilly();
    let layout = editor.layout();
    assert!(layout.closed);
    // 1 m either side of the start line is 2 m apart on a circuit.
    let near_end = layout.length_m - 1.0;
    assert!((lap_gap(1.0, near_end, layout) - 2.0).abs() < 1e-9);
    assert!((lap_gap(10.0, 4.0, layout) - 6.0).abs() < 1e-9);
}

#[test]
fn a_user_point_beside_a_fitted_marker_never_aborts_the_fit() {
    // Users' points just either side of the start line, and near the marker spots a fit picks.
    let mut editor = hilly();
    let near_end = station_at(editor.layout().length_m - 0.4, &ids(), editor.layout()).unwrap();
    editor.add_elevation_point(near_end, 0.0, 2).unwrap();
    let near_start = station_at(0.8, &ids(), editor.layout()).unwrap();
    editor.add_elevation_point(near_start, 0.0, 3).unwrap();
    let outcome = editor.fit_to_terrain(&spec(), None, false, 4).unwrap();
    // The two users' points stay and every fitted marker is a legal distance from them.
    assert_eq!(outcome.manual, 2);
    let layout = editor.layout();
    let points = editor.document().elevation_points();
    for a in points {
        for b in points.iter().filter(|b| b.id != a.id) {
            let (sa, sb) = (
                lap_s(&a.at, &ids(), layout).unwrap(),
                lap_s(&b.at, &ids(), layout).unwrap(),
            );
            assert!(lap_gap(sa, sb, layout) >= MIN_POINT_GAP_M);
        }
    }
}
