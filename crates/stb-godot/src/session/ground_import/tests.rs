//! Unit tests for the parent module.
use std::sync::Arc;

use stb_core::ground::HeightGrid;
use stb_core::sky::{GeoPoint, SkySettings};

use super::*;

/// The shared synthetic height file round 45 N, 7 E.
const HILLS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../stb-core/tests/fixtures/hills-45n-7e.tif"
);

/// A session on the default track, placed at 45 N, 7 E.
fn placed() -> Session {
    let mut session = Session::default();
    let sky = SkySettings {
        location: Some(GeoPoint {
            latitude_deg: 45.0,
            longitude_deg: 7.0,
        }),
        ..SkySettings::default()
    };
    session.editor.set_sky(sky, 0).unwrap();
    session
}

/// A 3 by 2 imported ramp rising east, moved 5 m east.
fn ramp() -> ImportedGround {
    ImportedGround {
        source: "ramp.tif".to_owned(),
        datum_m: 10.0,
        shift: (5.0, 0.0),
        grid: Arc::new(HeightGrid::from_heights(
            (0.0, 0.0),
            10.0,
            (3, 2),
            &[10.0, 11.0, 12.0, 10.0, 11.0, 12.0],
        )),
    }
}

#[test]
fn the_view_sums_up_the_ground() {
    let view = ground_view(&ramp());
    assert_eq!(view.source, "ramp.tif");
    assert_eq!(
        (view.datum_m, view.shift, view.spacing_m, view.size),
        (10.0, [5.0, 0.0], 10.0, [3, 2])
    );
    assert!((view.range_m[0] - 10.0).abs() < 1e-9 && (view.range_m[1] - 12.0).abs() < 1e-6);
    let flat = ImportedGround {
        grid: Arc::new(HeightGrid::from_heights(
            (0.0, 0.0),
            10.0,
            (2, 2),
            &[3.0; 4],
        )),
        ..ramp()
    };
    assert_eq!(ground_view(&flat).range_m, [3.0, 3.0]);
    assert_eq!(view.rect, ground_rect(&ramp()));
}

#[test]
fn the_rect_is_the_moved_grid_on_the_map() {
    assert_eq!(ground_rect(&ramp()), [5.0, -10.0, 25.0, -0.0]);
}

#[test]
fn the_shade_covers_the_moved_grid_north_up() {
    let shade = ground_shade(&ramp());
    assert_eq!((shade.width, shade.height), (3, 2));
    assert_eq!(shade.rgba.len(), 3 * 2 * 4);
    assert_eq!(shade.rect, [5.0, -10.0, 25.0, -0.0]);
    // Higher ground (east) is tinted browner: more red than the west column.
    assert!(shade.rgba[8] > shade.rgba[0]);
    assert!(shade.rgba.chunks_exact(4).all(|p| p[3] == SHADE_ALPHA));
    let flat = ImportedGround {
        grid: Arc::new(HeightGrid::from_heights(
            (0.0, 0.0),
            10.0,
            (2, 2),
            &[3.0; 4],
        )),
        ..ramp()
    };
    assert_eq!(ground_shade(&flat).rgba.len(), 16);
}

#[test]
fn a_file_is_imported_aligned_and_removed() {
    let mut session = placed();
    assert!(session.imported_ground().is_none() && session.imported_ground_shade().is_none());
    let report = session.import_ground(HILLS).unwrap();
    assert_eq!(report.covered, 1.0);
    let view = session.imported_ground().unwrap();
    assert_eq!(view.source, "hills-45n-7e.tif");
    assert!(view.range_m[1] - view.range_m[0] > 20.0);
    assert!(session.imported_ground_shade().is_some());
    session
        .align_imported_ground(view.datum_m + 2.0, [10.0, -20.0])
        .unwrap();
    assert_eq!(session.imported_ground().unwrap().shift, [10.0, -20.0]);
    assert!(session.align_imported_ground(0.0, [1e6, 0.0]).is_err());
    session.remove_imported_ground().unwrap();
    assert!(session.imported_ground().is_none());
}

#[test]
fn refused_imports_say_why() {
    let mut session = placed();
    assert!(
        session
            .import_ground("/no/such/file.tif")
            .unwrap_err()
            .contains("cannot open")
    );
    let folder = std::env::temp_dir();
    let not_a_file = session.import_ground(folder.to_str().unwrap()).unwrap_err();
    assert!(not_a_file.contains("not an ordinary file"), "{not_a_file}");
    let mut unplaced = Session::default();
    assert!(unplaced.import_ground(HILLS).unwrap_err().contains("place"));
    assert!(unplaced.align_imported_ground(0.0, [0.0, 0.0]).is_err());
}
