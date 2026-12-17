//! Golden test for fitting the road to the terrain (T-226 to T-230): the imported-ground
//! circuit (about 40 m of ridges and a bowl) is fitted, so its road follows the ground,
//! and the land held at the road's height, then sloped to the ground, must meet the road
//! and the areas with no gaps, in an export that passes the validator.

use stb_core::editor::{Editor, open_file};
use stb_core::export::{ExportSpec, write_files};
use stb_core::ground::Landform;
use stb_core::surface::RoadSurface;
use stb_core::terrain::SeamShape;
use stb_core::terrain_fit::FitSpec;

#[allow(
    dead_code,
    reason = "shared by several test files, each uses part of it"
)]
mod common;
use common::{EXPORT_WARNINGS, TEXTURE_SIDE, assert_warnings, validate};

/// The circuit on imported ground, opened in an editor.
fn circuit() -> Editor {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ground-import-circuit.stbtrack"
    );
    let doc = open_file(&std::fs::read_to_string(fixture).unwrap()).unwrap();
    let mut editor = Editor::default();
    editor.open(doc, 0).unwrap();
    editor
}

/// The settings the test fits with: a 0.5 m band and a 12 % grade (the defaults).
fn spec() -> FitSpec {
    FitSpec::default()
}

#[test]
fn a_fitted_road_follows_the_ground_and_the_export_validates() {
    // The fit makes points, and along the lap the road is near the ground (or as near as
    // the grade limit allows).
    let mut editor = circuit();
    let shape = SeamShape {
        hold_m: 7.5,
        falloff_m: 7.5,
    };
    let outcome = editor
        .fit_to_terrain(&spec(), Some(shape), true, 1)
        .unwrap();
    assert!(outcome.created >= 4, "{outcome:?}");
    let baseline = editor.elevation_baseline().unwrap();
    let doc = editor.document();
    let land = Landform::with_curves(doc.terrain_points(), doc.terrain_curves())
        .with_relief(doc.relief())
        .with_imported(doc.imported_ground());
    let layout = editor.layout();
    let (mut worst, mut count) = (0.0_f64, 0);
    for i in 0..200 {
        let s = f64::from(i) * layout.length_m / 200.0;
        let pose = layout.track_at(s).pose;
        let ground = land.height_at((pose.x, pose.y));
        let section = baseline.section(s);
        worst = worst.max((f64::midpoint(section.left_m, section.right_m) - ground).abs());
        count += 1;
    }
    // The ridges are gentle enough for a 12 % grade, so the band holds nearly everywhere.
    assert!(worst < 3.0, "worst {worst} m over {count} samples");
    // The export meets itself: no gaps between road, areas and land.
    let mut export = ExportSpec::new("fit_circuit");
    export.texture_side = TEXTURE_SIDE;
    let built = editor.build_export(&export).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let folder = write_files(dir.path(), &built.files).unwrap();
    let report = validate(&folder);
    assert!(
        report.to_text().contains("[PASS] ground-gaps"),
        "{}",
        report.to_text()
    );
    assert_warnings(&report, &EXPORT_WARNINGS);
}

#[test]
fn a_fitted_track_saves_and_reopens_with_its_shape_and_points() {
    let mut editor = circuit();
    editor.fit_to_terrain(&spec(), None, true, 1).unwrap();
    let id = editor.document().elevation_points()[1].id.clone();
    editor
        .set_elevation_shape(&id, Some(20.0), None, 2)
        .unwrap();
    let text = editor.document().to_file_text("", "2026-12-16T00:00:00Z");
    let again = open_file(&text).unwrap();
    assert_eq!(again.land_shape(), editor.document().land_shape());
    assert_eq!(
        again.elevation_points(),
        editor.document().elevation_points()
    );
    assert!(again.elevation_points().iter().any(|p| p.auto));
}

#[test]
fn a_cliff_and_a_bench_both_export_without_gaps() {
    // The extremes of the controls: nothing held or sloped, and the widest of both.
    for (hold_m, falloff_m) in [(0.0, 0.0), (90.0, 90.0)] {
        let mut editor = circuit();
        let shape = SeamShape { hold_m, falloff_m };
        editor
            .fit_to_terrain(&spec(), Some(shape), true, 1)
            .unwrap();
        let mut export = ExportSpec::new("fit_extremes");
        export.texture_side = TEXTURE_SIDE;
        let built = editor.build_export(&export).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let folder = write_files(dir.path(), &built.files).unwrap();
        let report = validate(&folder);
        assert!(
            report.to_text().contains("[PASS] ground-gaps"),
            "hold {hold_m} falloff {falloff_m}: {}",
            report.to_text()
        );
    }
}
