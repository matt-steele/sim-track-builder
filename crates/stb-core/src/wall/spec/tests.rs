//! Unit tests for the parent module.
use super::*;

/// A concrete wall on the left of `e1`, from a tenth to nine tenths along it.
fn wall() -> Wall {
    Wall::new(
        "w1",
        WallKind::Concrete,
        Side::Left,
        Station::new("e1", 0.1),
        Station::new("e1", 0.9),
    )
}

#[test]
fn kinds_have_names_labels_and_sizes() {
    for kind in WallKind::ALL {
        // Every name reads back as its kind, and labels are words.
        assert_eq!(WallKind::from_name(kind.name()), Some(kind));
        assert!(!kind.label().is_empty());
        // Defaults fit the limits, and every wall has some thickness.
        assert!((MIN_HEIGHT_M..=MAX_HEIGHT_M).contains(&kind.default_height_m()));
        assert!(kind.thickness_m() > 0.0);
    }
    assert_eq!(WallKind::from_name("hedge"), None);
    assert_eq!(WallKind::TyreWall.name(), "tyreWall");
    assert_eq!(WallKind::CatchFence.label(), "Catch fence");
    // A fence is the tallest and thinnest.
    assert!(WallKind::CatchFence.default_height_m() > WallKind::Concrete.default_height_m());
    assert!(WallKind::CatchFence.thickness_m() < WallKind::Armco.thickness_m());
}

#[test]
fn new_walls_take_their_kind_defaults() {
    let w = wall();
    assert_eq!(w.height_m, WallKind::Concrete.default_height_m());
    assert_eq!(w.offset_m, DEFAULT_OFFSET_M);
    assert_eq!(w.check(), Ok(()));
}

#[test]
fn check_refuses_bad_values() {
    let bad = |change: fn(&mut Wall)| {
        let mut w = wall();
        change(&mut w);
        w.check()
    };
    assert_eq!(bad(|w| w.height_m = 0.1), Err(WallError::BadHeight(0.1)));
    assert_eq!(bad(|w| w.height_m = 11.0), Err(WallError::BadHeight(11.0)));
    assert!(matches!(
        bad(|w| w.height_m = f64::NAN),
        Err(WallError::BadHeight(_))
    ));
    assert_eq!(bad(|w| w.offset_m = -1.0), Err(WallError::BadOffset(-1.0)));
    assert_eq!(
        bad(|w| w.offset_m = 201.0),
        Err(WallError::BadOffset(201.0))
    );
    assert_eq!(
        bad(|w| w.end.fraction = 1.5),
        Err(WallError::BadFraction(1.5))
    );
    // The limits themselves are fine.
    assert_eq!(bad(|w| w.offset_m = 0.0), Ok(()));
    assert_eq!(bad(|w| w.height_m = MAX_HEIGHT_M), Ok(()));
}

#[test]
fn every_error_reads_as_a_sentence() {
    let errors = [
        WallError::BadHeight(0.0),
        WallError::BadOffset(-1.0),
        WallError::BadFraction(2.0),
        WallError::NoSuchElement("e9".into()),
        WallError::Backwards,
        WallError::TooShort(0.5),
        WallError::TooFarInside,
    ];
    for e in errors {
        assert!(e.to_string().len() > 10, "{e:?}");
    }
    assert!(
        WallError::NoSuchElement("e9".into())
            .to_string()
            .contains("e9")
    );
    assert!(WallError::TooShort(0.5).to_string().contains("0.50"));
}

#[test]
fn stations_are_start_then_end() {
    let w = wall();
    let all: Vec<&Station> = w.stations().collect();
    assert_eq!(all, vec![&w.start, &w.end]);
}

#[test]
fn reversing_keeps_the_wall_in_place() {
    let r = wall().reversed();
    // The side flips and the ends swap, measured from the element's other end.
    assert_eq!(r.side, Side::Right);
    assert_eq!(r.start, Station::new("e1", 1.0 - 0.9));
    assert_eq!(r.end, Station::new("e1", 1.0 - 0.1));
    assert_eq!(
        (r.kind, r.height_m, r.offset_m),
        (WallKind::Concrete, 1.0, DEFAULT_OFFSET_M)
    );
    // Twice is the same wall (within the fractions' rounding).
    let twice = r.reversed();
    assert_eq!(twice.side, Side::Left);
    assert!((twice.start.fraction - 0.1).abs() < 1e-12);
}

#[test]
fn walls_save_as_camel_case_json() {
    let json = serde_json::to_value(wall()).unwrap();
    assert_eq!(json["kind"], "concrete");
    assert_eq!(json["side"], "left");
    assert_eq!(json["offsetM"], DEFAULT_OFFSET_M);
    assert_eq!(json["heightM"], 1.0);
    assert_eq!(json["start"]["element"], "e1");
    let back: Wall = serde_json::from_value(json).unwrap();
    assert_eq!(back, wall());
}

#[test]
fn curve_points_are_checked_and_counted_among_the_stations() {
    let mut w = wall();
    w.points.push(WallPoint::new(Station::new("e2", 0.5), 6.0));
    assert!(w.check().is_ok());
    assert_eq!(w.stations().count(), 3);
    assert_eq!(w.widest_offset_m(), 6.0);
    // A point out of range, off its element, or one too many.
    w.points[0].offset_m = MAX_OFFSET_M + 1.0;
    assert_eq!(w.check(), Err(WallError::BadOffset(MAX_OFFSET_M + 1.0)));
    w.points[0] = WallPoint::new(Station::new("e2", 1.5), 6.0);
    assert!(matches!(w.check(), Err(WallError::BadFraction(_))));
    w.points = vec![WallPoint::new(Station::new("e1", 0.5), 6.0); MAX_WALL_POINTS + 1];
    assert_eq!(w.check(), Err(WallError::TooManyPoints));
    assert!(WallError::TooManyPoints.to_string().contains("at most"));
    assert!(WallError::BadPoint.to_string().contains("curve points"));
}

#[test]
fn a_wall_without_points_saves_without_the_field() {
    let json = serde_json::to_value(wall()).unwrap();
    assert!(json.get("points").is_none());
    let back: Wall = serde_json::from_value(json).unwrap();
    assert!(back.points.is_empty());
}

#[test]
fn layers_thicken_a_metal_barrier_and_only_that() {
    let mut w = wall();
    w.kind = WallKind::Armco;
    assert_eq!(w.thickness_m(), WallKind::Armco.thickness_m());
    w.layers = 2;
    assert!((w.thickness_m() - (0.3 + 2.0 * LAYER_DEPTH_M)).abs() < 1e-9);
    assert_eq!(w.check(), Ok(()));
    // At most three, and none on another kind.
    w.layers = MAX_LAYERS + 1;
    assert_eq!(w.check(), Err(WallError::BadLayers(MAX_LAYERS + 1)));
    w.layers = 1;
    w.kind = WallKind::Concrete;
    assert_eq!(w.check(), Err(WallError::BadLayers(1)));
    assert!(
        WallError::BadLayers(1)
            .to_string()
            .contains("metal barrier")
    );
}

#[test]
fn layers_and_ad_save_only_when_set_and_read_back() {
    let mut w = wall();
    w.kind = WallKind::Armco;
    let json = serde_json::to_value(&w).unwrap();
    assert!(json.get("layers").is_none() && json.get("ad").is_none());
    w.layers = 3;
    w.ad = true;
    let json = serde_json::to_value(&w).unwrap();
    assert_eq!(json["layers"], 3);
    let back: Wall = serde_json::from_value(json).unwrap();
    assert_eq!((back.layers, back.ad), (3, true));
}
