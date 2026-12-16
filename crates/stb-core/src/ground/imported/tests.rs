//! Unit tests for the parent module.
use super::*;

/// Imported ground over a 5 by 4 grid at 10 m whose real heights are 300 m plus the
/// column, measured from 300 m.
fn ground() -> ImportedGround {
    let heights: Vec<f32> = (0..4)
        .flat_map(|_| (0..5).map(|c| 300.0 + c as f32))
        .collect();
    ImportedGround {
        source: "n36_w122.tif".to_owned(),
        datum_m: 300.0,
        shift: (0.0, 0.0),
        grid: Arc::new(HeightGrid::from_heights(
            (-20.0, -15.0),
            10.0,
            (5, 4),
            &heights,
        )),
    }
}

#[test]
fn heights_are_measured_from_the_datum_and_moved_by_the_shift() {
    let mut g = ground();
    assert!((g.height_at((0.0, 0.0)) - 2.0).abs() < 1e-3);
    g.shift = (10.0, 0.0);
    assert!((g.height_at((0.0, 0.0)) - 1.0).abs() < 1e-3);
    g.datum_m = 299.0;
    assert!((g.height_at((0.0, 0.0)) - 2.0).abs() < 1e-3);
    let (low, high) = g.height_range();
    assert!(low <= 1.0 && high >= 5.0);
}

#[test]
fn equal_when_settings_and_heights_match() {
    let a = ground();
    let b = a.clone();
    assert_eq!(a, b);
    let rebuilt = ImportedGround {
        grid: Arc::new((*a.grid).clone()),
        ..a.clone()
    };
    assert_eq!(a, rebuilt);
    let mut moved = a.clone();
    moved.shift.1 = 1.0;
    assert_ne!(a, moved);
}

#[test]
fn check_refuses_bad_settings() {
    assert_eq!(ground().check(), Ok(()));
    let mut long = ground();
    long.source = "x".repeat(MAX_SOURCE_CHARS + 1);
    assert!(long.check().is_err());
    let mut deep = ground();
    deep.datum_m = -20_000.0;
    assert!(deep.check().is_err());
    let mut far = ground();
    far.shift = (0.0, MAX_SHIFT_M + 1.0);
    assert!(far.check().is_err());
    let mut fine = ground();
    Arc::make_mut(&mut fine.grid).spacing_m = 1.0;
    assert!(fine.check().is_err());
}

#[test]
fn the_save_form_round_trips() {
    let mut g = ground();
    g.shift = (3.0, -4.0);
    let save = ImportedGroundSave::from(&g);
    assert_eq!(save.shift_north_m, -4.0);
    let json = serde_json::to_value(&save).unwrap();
    assert!(json.get("levels").is_some() && json.get("datumM").is_some());
    let back: ImportedGroundSave = serde_json::from_value(json).unwrap();
    assert_eq!(back.ground(), Some(g));
}

#[test]
fn a_broken_save_is_refused() {
    let save = ImportedGroundSave::from(&ground());
    let bad_text = ImportedGroundSave {
        levels: "!!".to_owned(),
        ..save.clone()
    };
    assert_eq!(bad_text.ground(), None);
    let short = ImportedGroundSave {
        levels: BASE64.encode([0u8; 6]),
        ..save.clone()
    };
    assert_eq!(short.ground(), None);
    let huge = ImportedGroundSave {
        levels: "A".repeat(3 << 20),
        ..save.clone()
    };
    assert_eq!(huge.ground(), None);
    let far = ImportedGroundSave {
        datum_m: 1e9,
        ..save
    };
    assert_eq!(far.ground(), None);
}
