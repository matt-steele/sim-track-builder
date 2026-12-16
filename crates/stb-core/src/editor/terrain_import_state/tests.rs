//! Unit tests for the parent module.
use std::io::Cursor;

use super::*;
use crate::dem::test_tiff::TestTiff;
use crate::editor::{Document, FileMeta};
use crate::ground::MAX_SHIFT_M;
use crate::pit::test_support::{ids, stadium_spec};
use crate::sky::{GeoPoint, SkySettings};

/// Where the test track is.
const PLACE: GeoPoint = GeoPoint {
    latitude_deg: 51.0,
    longitude_deg: -1.0,
};

/// A latitude and longitude file about 5 km square round [`PLACE`], 250 m high there and
/// rising 1 m per 0.001 degree east.
fn file() -> Vec<u8> {
    let step = 0.0002;
    TestTiff::geographic(400, 400, (-1.04, 51.04), step, |c, _| {
        (250.0 + 1000.0 * (-1.04 + (f64::from(c) + 0.5) * step + 1.0)) as f32
    })
    .bytes()
}

/// An editor on the stadium, placed at [`PLACE`] unless `placed` is false.
fn editor(placed: bool) -> Editor {
    let mut ed = Editor::default();
    let mut doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    if placed {
        let sky = SkySettings {
            location: Some(PLACE),
            ..SkySettings::default()
        };
        doc.set_sky(sky).unwrap();
    }
    ed.open(doc, 0).unwrap();
    ed
}

#[test]
fn guarded_turns_a_panic_into_an_error() {
    assert_eq!(guarded(|| Ok(3)), Ok(3));
    assert_eq!(
        guarded::<()>(|| Err(DemError::Outside)),
        Err(DemError::Outside)
    );
    let panicked = guarded::<()>(|| panic!("decoder bug"));
    assert!(matches!(panicked, Err(DemError::Unreadable(_))));
}

#[test]
fn file_name_keeps_only_the_name() {
    assert_eq!(file_name("/home/me/dem/n36_w122.tif"), "n36_w122.tif");
    assert_eq!(file_name("C:\\maps\\laguna.tiff"), "laguna.tiff");
    assert_eq!(file_name("plain.tif"), "plain.tif");
    assert_eq!(file_name(&"x".repeat(500)).len(), MAX_SOURCE_CHARS);
}

#[test]
fn import_area_is_the_road_box_and_the_margin() {
    let ed = editor(true);
    let (low, high) = ed.import_area();
    let xs = ed.layout().samples.iter().map(|s| s.pose.x);
    let min_x = xs.fold(f64::INFINITY, f64::min);
    assert!((low.0 - (min_x - IMPORT_MARGIN_M)).abs() < 1e-9);
    assert!(high.0 > low.0 && high.1 > low.1);
}

#[test]
fn an_import_starts_level_with_the_road_and_undoes() {
    let mut ed = editor(true);
    let samples = ed.layout().samples.clone();
    let report = ed
        .import_ground(Cursor::new(file()), "/maps/test.tif", 1_000)
        .unwrap();
    assert_eq!(report.covered, 1.0);
    assert!(report.spacing_m >= report.file_spacing_m.min(4.0));
    let ground = ed.document().imported_ground().unwrap();
    assert_eq!(ground.source, "test.tif");
    // The real ground is about 250 m at the place; 0 m in the track is near that.
    assert!((ground.datum_m - 250.0).abs() < 5.0);
    assert_eq!(report.datum_m, ground.datum_m);
    let mean: f64 = samples
        .iter()
        .map(|s| ground.height_at((s.pose.x, s.pose.y)))
        .sum::<f64>()
        / samples.len() as f64;
    assert!(mean.abs() < 0.1);
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert!(ed.document().imported_ground().is_none());
}

#[test]
fn an_import_needs_a_place_and_a_good_file() {
    let mut ed = editor(false);
    let e = ed
        .import_ground(Cursor::new(file()), "t.tif", 0)
        .unwrap_err();
    assert!(e.to_string().contains("place"));
    let mut placed = editor(true);
    assert!(
        placed
            .import_ground(Cursor::new(b"junk".to_vec()), "t.tif", 0)
            .is_err()
    );
    assert!(placed.document().imported_ground().is_none());
}

#[test]
fn alignment_moves_the_ground_in_one_step_and_removal_clears_it() {
    let mut ed = editor(true);
    assert!(ed.align_imported_ground(0.0, (0.0, 0.0), 0).is_err());
    ed.import_ground(Cursor::new(file()), "t.tif", 1_000)
        .unwrap();
    let datum = ed.document().imported_ground().unwrap().datum_m;
    ed.align_imported_ground(datum + 1.0, (5.0, 0.0), 5_000)
        .unwrap();
    ed.align_imported_ground(datum + 2.0, (10.0, -4.0), 5_100)
        .unwrap();
    let ground = ed.document().imported_ground().unwrap();
    assert_eq!((ground.datum_m, ground.shift), (datum + 2.0, (10.0, -4.0)));
    assert!(
        ed.align_imported_ground(datum, (MAX_SHIFT_M * 2.0, 0.0), 9_000)
            .is_err()
    );
    assert!(ed.undo());
    assert_eq!(ed.document().imported_ground().unwrap().shift, (0.0, 0.0));
    ed.remove_imported_ground(10_000).unwrap();
    assert!(ed.document().imported_ground().is_none());
}
