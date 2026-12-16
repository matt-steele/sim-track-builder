//! Unit tests for the parent module.
use super::*;

/// A point at world (`x`, `z`) raised `height_m`.
fn at(x: f64, z: f64, height_m: f64) -> CurvePoint {
    CurvePoint { x, z, height_m }
}

/// Curve `id` through `points` with the default widths.
fn curve(id: &str, points: Vec<CurvePoint>) -> TerrainCurve {
    TerrainCurve {
        id: id.to_owned(),
        points,
        top_width_m: DEFAULT_TOP_WIDTH_M,
        falloff_m: DEFAULT_CURVE_FALLOFF_M,
    }
}

#[test]
fn every_error_has_a_distinct_message() {
    // Each case names its limit and no two read the same.
    let all = [
        TerrainCurveError::PointCount,
        TerrainCurveError::BadPosition,
        TerrainCurveError::BadHeight,
        TerrainCurveError::PointsTooClose,
        TerrainCurveError::TooLong,
        TerrainCurveError::TooSteep,
        TerrainCurveError::BadTopWidth,
        TerrainCurveError::BadFalloff,
    ];
    let texts: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert!(texts[0].contains("128"));
    assert!(texts[1].contains("50000"));
    assert!(texts[2].contains("500"));
    assert!(texts[3].contains('1'));
    assert!(texts[4].contains("10000"));
    assert!(texts[5].contains("per metre"));
    assert!(texts[6].contains("200"));
    assert!(texts[7].contains("10") && texts[7].contains("2000"));
    for (i, t) in texts.iter().enumerate() {
        assert!(texts[i + 1..].iter().all(|o| o != t), "duplicate: {t}");
    }
}

#[test]
fn plan_turns_world_z_into_north() {
    // World Z points south, so the plan's north is -z.
    assert_eq!(at(75.0, -150.0, 6.0).plan(), (75.0, 150.0));
}

#[test]
fn check_accepts_sane_curves_and_names_the_first_problem() {
    use TerrainCurveError as E;
    // A good curve, a one-point curve, then one bad value at a time, including NaN.
    let good = curve("c1", vec![at(0.0, 0.0, 3.0), at(50.0, 0.0, -2.0)]);
    assert_eq!(good.check(), Ok(()));
    assert_eq!(curve("c1", vec![at(0.0, 0.0, 3.0)]).check(), Ok(()));
    let with = |change: fn(&mut TerrainCurve)| {
        let mut c = good.clone();
        change(&mut c);
        c.check()
    };
    assert_eq!(with(|c| c.points.clear()), Err(E::PointCount));
    assert_eq!(
        with(|c| c.points = (0..=MAX_CURVE_POINTS)
            .map(|i| at(i as f64 * 2.0, 0.0, 0.0))
            .collect()),
        Err(E::PointCount)
    );
    assert_eq!(with(|c| c.points[1].x = f64::NAN), Err(E::BadPosition));
    assert_eq!(with(|c| c.points[0].z = 60_000.0), Err(E::BadPosition));
    assert_eq!(with(|c| c.points[1].height_m = -501.0), Err(E::BadHeight));
    assert_eq!(with(|c| c.points[1].x = 0.5), Err(E::PointsTooClose));
    // A 100 m spike 1 m from its neighbour is too steep; 50 m over 50 m is not.
    assert_eq!(with(|c| c.points[1].x = 1.0), Err(E::TooSteep));
    assert_eq!(with(|c| c.points[1].height_m = 53.0), Ok(()));
    assert_eq!(with(|c| c.points[1].height_m = 54.0), Err(E::TooSteep));
    // A zig-zag of 128 points 100 m apart is 12.7 km: too long.
    let zigzag = |c: &mut TerrainCurve| {
        c.points = (0..MAX_CURVE_POINTS)
            .map(|i| at(0.0, if i % 2 == 0 { 0.0 } else { 100.0 }, 0.0))
            .collect();
    };
    assert_eq!(with(zigzag), Err(E::TooLong));
    assert_eq!(with(|c| c.top_width_m = -1.0), Err(E::BadTopWidth));
    assert_eq!(with(|c| c.top_width_m = f64::NAN), Err(E::BadTopWidth));
    assert_eq!(with(|c| c.falloff_m = 5.0), Err(E::BadFalloff));
    assert_eq!(
        with(|c| c.falloff_m = MAX_CURVE_FALLOFF_M + 1.0),
        Err(E::BadFalloff)
    );
}

#[test]
fn check_curves_wants_few_unique_good_curves() {
    // Good, then too many, a repeated id, an empty id, and a bad curve.
    let one = curve("c1", vec![at(0.0, 0.0, 1.0)]);
    assert_eq!(
        check_curves(&[one.clone(), curve("c2", vec![at(9.0, 9.0, 1.0)])]),
        Ok(())
    );
    let many: Vec<TerrainCurve> = (0..=MAX_TERRAIN_CURVES)
        .map(|i| curve(&format!("c{i}"), vec![at(0.0, 0.0, 1.0)]))
        .collect();
    assert!(check_curves(&many).unwrap_err().contains("64"));
    assert!(
        check_curves(&[one.clone(), one.clone()])
            .unwrap_err()
            .contains("unique")
    );
    assert!(check_curves(&[curve("", vec![at(0.0, 0.0, 1.0)])]).is_err());
    // 3 curves of 9.9 km each are each fine but too long together.
    let long = |id: &str| {
        let points = (0..100)
            .map(|i| at(0.0, f64::from(i % 2) * 99.0, 0.0))
            .collect();
        curve(id, points)
    };
    assert!((long("c1").length_m() - 9_801.0).abs() < 1e-9);
    assert_eq!(check_curves(&[long("c1"), long("c2")]), Ok(()));
    let three = [long("c1"), long("c2"), long("c3")];
    assert!(check_curves(&three).unwrap_err().contains("together"));
    let bad = curve("c1", Vec::new());
    assert_eq!(
        check_curves(&[bad]),
        Err(TerrainCurveError::PointCount.to_string())
    );
}

#[test]
fn curves_save_with_camel_case_fields() {
    // The save's field names, and a round trip.
    let c = curve("c1", vec![at(1.0, 2.0, 3.0)]);
    let json = serde_json::to_value(&c).unwrap();
    assert_eq!(json["topWidthM"], DEFAULT_TOP_WIDTH_M);
    assert_eq!(json["falloffM"], DEFAULT_CURVE_FALLOFF_M);
    assert_eq!(json["points"][0]["heightM"], 3.0);
    assert_eq!(serde_json::from_value::<TerrainCurve>(json).unwrap(), c);
}
