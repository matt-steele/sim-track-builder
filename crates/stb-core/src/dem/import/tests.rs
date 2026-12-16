//! Unit tests for the parent module.
use std::io::Cursor;

use super::*;
use crate::dem::geodesy::utm_forward;
use crate::dem::test_tiff::TestTiff;

/// The place the test files are round.
const PLACE: GeoPoint = GeoPoint {
    latitude_deg: 51.0,
    longitude_deg: -1.0,
};

/// A real height that rises 1 m per 0.001 degree east and 2 m per 0.001 degree north.
fn real_height(lon: f64, lat: f64) -> f64 {
    100.0 + 1000.0 * (lon + 1.0) + 2000.0 * (lat - 51.0)
}

/// A 100 by 100 latitude and longitude file centred on [`PLACE`], 0.0002 degree pixels.
fn geographic() -> TestTiff {
    let step = 0.0002;
    TestTiff::geographic(100, 100, (-1.01, 51.01), step, |c, r| {
        let lon = -1.01 + (f64::from(c) + 0.5) * step;
        let lat = 51.01 - (f64::from(r) + 0.5) * step;
        real_height(lon, lat) as f32
    })
}

/// Covering 300 m round the place.
fn spec() -> ImportSpec {
    ImportSpec {
        place: PLACE,
        north_deg: 0.0,
        area: ((-300.0, -300.0), (300.0, 300.0)),
    }
}

/// Imports `tiff` with `spec`.
fn import(tiff: &TestTiff, spec: &ImportSpec) -> Result<ImportedHeights, DemError> {
    import_heights(Cursor::new(tiff.bytes()), spec)
}

/// Asserts the grid's height at plan point `p` matches the real ground there.
fn assert_real(heights: &ImportedHeights, spec: &ImportSpec, p: PlanPoint) {
    let (e, n) = plan_to_true(p, spec.north_deg);
    let geo = TangentPlane::new(spec.place).to_geo(e, n);
    let want = real_height(geo.longitude_deg, geo.latitude_deg);
    let got = heights.grid.height_at(p);
    assert!((got - want).abs() < 0.01, "at {p:?}: {got} for {want}");
}

#[test]
fn plan_to_true_turns_by_north() {
    assert_eq!(plan_to_true((3.0, 4.0), 0.0), (3.0, 4.0));
    // True north 90 degrees clockwise of plan north: the plan's east is true north and
    // the plan's north is true west.
    let (e, n) = plan_to_true((1.0, 0.0), 90.0);
    assert!(e.abs() < 1e-12 && (n - 1.0).abs() < 1e-12);
    let (e, n) = plan_to_true((0.0, 1.0), 90.0);
    assert!((e + 1.0).abs() < 1e-12 && n.abs() < 1e-12);
}

#[test]
fn grid_size_fits_the_node_limit() {
    assert_eq!(
        grid_size(((0.0, 0.0), (100.0, 40.0)), 10.0),
        Ok((10.0, 11, 5))
    );
    // Finer than the land's grid is not kept.
    assert_eq!(
        grid_size(((0.0, 0.0), (8.0, 8.0)), 1.0).unwrap().0,
        MIN_IMPORT_SPACING_M
    );
    let (spacing, cols, rows) = grid_size(((0.0, 0.0), (10_000.0, 10_000.0)), 4.0).unwrap();
    assert!(spacing > 4.0 && cols * rows <= MAX_GRID_NODES);
    assert!(grid_size(((0.0, 0.0), (1e6, 1e6)), 4.0).is_err());
    assert_eq!(grid_size(((0.0, 0.0), (0.0, 0.0)), 4.0).unwrap().1, 2);
    // Sizes that are not numbers, or too large to count in integers, are refused.
    for (area, spacing) in [
        (((0.0, 0.0), (f64::NAN, 10.0)), 4.0),
        (((0.0, 0.0), (f64::INFINITY, 10.0)), 4.0),
        (((f64::NEG_INFINITY, 0.0), (0.0, 10.0)), 4.0),
        (((0.0, 0.0), (10.0, 10.0)), f64::NAN),
        (((0.0, 0.0), (10.0, 10.0)), 0.0),
        (((0.0, 0.0), (1e300, 1e300)), 4.0),
    ] {
        assert!(matches!(
            grid_size(area, spacing),
            Err(DemError::TooLarge(_))
        ));
    }
}

#[test]
fn check_relief_refuses_spikes() {
    assert!(check_relief(&[100.0, f32::NAN, 100.0 + MAX_IMPORT_RELIEF_M as f32]).is_ok());
    let spike = check_relief(&[100.0, 11_999.0]).unwrap_err();
    assert!(matches!(spike, DemError::Implausible(_)));
    assert!(spike.to_string().contains("11899 m"), "{spike}");
    assert!(check_relief(&[]).is_ok());
}

#[test]
fn window_of_pads_and_clips() {
    let w = window_of(&[(10.2, 5.5), (20.7, 8.0)], 100, 100).unwrap();
    assert_eq!(
        w,
        PixelWindow {
            col0: 8,
            row0: 3,
            cols: 16,
            rows: 8
        }
    );
    let edge = window_of(&[(0.5, 0.5), (99.5, 99.5)], 100, 100).unwrap();
    assert_eq!(
        edge,
        PixelWindow {
            col0: 0,
            row0: 0,
            cols: 100,
            rows: 100
        }
    );
    assert_eq!(window_of(&[(-50.0, 5.0)], 100, 100), None);
}

#[test]
fn file_spacing_reads_the_pixel_size() {
    let spacing = file_spacing_m(&|p: PlanPoint| (p.0 / 30.0, -p.1 / 10.0));
    assert!((spacing - 10.0).abs() < 1e-9);
}

#[test]
fn a_latitude_longitude_file_gives_the_real_heights() {
    let heights = import(&geographic(), &spec()).unwrap();
    assert_eq!(heights.covered, 1.0);
    // 0.0002 degree east at 51 N is about 14 m.
    assert!((heights.file_spacing_m - 14.0).abs() < 0.1);
    for p in [(0.0, 0.0), (150.0, -220.0), (-280.0, 280.0)] {
        assert_real(&heights, &spec(), p);
    }
}

#[test]
fn a_turned_plan_reads_the_turned_ground() {
    let turned = ImportSpec {
        north_deg: 30.0,
        ..spec()
    };
    let heights = import(&geographic(), &turned).unwrap();
    for p in [(100.0, 0.0), (-200.0, 150.0)] {
        assert_real(&heights, &turned, p);
    }
}

#[test]
fn a_utm_file_gives_the_real_heights() {
    // 10 m UTM zone 30 pixels round the place; height rises 1 m per 100 m east.
    let (e0, n0) = utm_forward(PLACE, 30, false);
    let corner = (
        (e0 / 10.0).floor() * 10.0 - 500.0,
        (n0 / 10.0).floor() * 10.0 + 500.0,
    );
    let mut tiff = TestTiff::geographic(100, 100, corner, 10.0, |c, _| {
        ((corner.0 + (f64::from(c) + 0.5) * 10.0 - e0) / 100.0) as f32
    });
    tiff.geokeys = Some(vec![(1024, 1), (3072, 32630)]);
    let heights = import(&tiff, &spec()).unwrap();
    assert_eq!(heights.covered, 1.0);
    let p = TangentPlane::new(PLACE).to_geo(200.0, 100.0);
    let want = (utm_forward(p, 30, false).0 - e0) / 100.0;
    assert!((heights.grid.height_at((200.0, 100.0)) - want).abs() < 0.01);
}

#[test]
fn files_that_miss_the_track_are_refused() {
    let far = ImportSpec {
        place: GeoPoint {
            latitude_deg: 40.0,
            longitude_deg: 10.0,
        },
        ..spec()
    };
    assert_eq!(import(&geographic(), &far), Err(DemError::Outside));
    // Mostly past the file's east edge.
    let edge = ImportSpec {
        area: ((500.0, -300.0), (2000.0, 300.0)),
        ..spec()
    };
    assert_eq!(import(&geographic(), &edge), Err(DemError::TooSparse));
    let nowhere = ImportSpec {
        place: GeoPoint {
            latitude_deg: 100.0,
            longitude_deg: 0.0,
        },
        ..spec()
    };
    assert_eq!(import(&geographic(), &nowhere), Err(DemError::NoPlace));
}

#[test]
fn a_spike_in_the_file_is_refused() {
    let mut tiff = geographic();
    let (w, h) = (tiff.width as usize, tiff.height as usize);
    tiff.values[(h / 2) * w + w / 2] = 11_999.0;
    assert!(matches!(
        import(&tiff, &spec()),
        Err(DemError::Implausible(_))
    ));
}

#[test]
fn partly_covered_areas_carry_on_from_the_edge() {
    // The file reaches about 700 m east: a third of the area is past it.
    let part = ImportSpec {
        area: ((-300.0, -300.0), (1200.0, 300.0)),
        ..spec()
    };
    let heights = import(&geographic(), &part).unwrap();
    assert!(heights.covered > 0.5 && heights.covered < 0.75);
    let inside = heights.grid.height_at((690.0, 0.0));
    assert!((heights.grid.height_at((1190.0, 0.0)) - inside).abs() < 0.5);
}

#[test]
fn holes_in_the_file_are_filled() {
    let mut tiff = geographic();
    tiff.nodata = Some("-9999".to_owned());
    for r in 45..55 {
        for c in 45..55 {
            tiff.values[r * 100 + c] = -9999.0;
        }
    }
    let heights = import(&tiff, &spec()).unwrap();
    assert!(heights.covered < 1.0);
    let h = heights.grid.height_at((0.0, 0.0));
    assert!(h.is_finite() && (h - 100.0).abs() < 2.0);
}

#[test]
fn the_shared_hills_file_is_current_and_imports() {
    // The committed file holds what the writer makes (STB_WRITE_FIXTURES=1 rewrites it);
    // the heights are compared, as another Deflate version may pack them differently.
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/hills-45n-7e.tif"
    );
    let bytes = crate::dem::test_tiff::hills_fixture().bytes();
    if std::env::var_os("STB_WRITE_FIXTURES").is_some() {
        std::fs::write(path, &bytes).unwrap();
    }
    let all = PixelWindow {
        col0: 0,
        row0: 0,
        cols: 160,
        rows: 120,
    };
    let read = |b: Vec<u8>| {
        DemFile::open(Cursor::new(b))
            .unwrap()
            .read_window(all)
            .unwrap()
    };
    let committed = read(std::fs::read(path).unwrap());
    assert_eq!(
        committed,
        read(bytes.clone()),
        "run with STB_WRITE_FIXTURES=1"
    );
    let place = GeoPoint {
        latitude_deg: 45.0,
        longitude_deg: 7.0,
    };
    let spec = ImportSpec {
        place,
        north_deg: 0.0,
        area: ((-1000.0, -1000.0), (1000.0, 1000.0)),
    };
    let heights = import_heights(Cursor::new(bytes), &spec).unwrap();
    assert_eq!(heights.covered, 1.0);
    let want = crate::dem::test_tiff::hills_height(7.0, 45.0);
    assert!((heights.grid.height_at((0.0, 0.0)) - f64::from(want)).abs() < 0.1);
}
