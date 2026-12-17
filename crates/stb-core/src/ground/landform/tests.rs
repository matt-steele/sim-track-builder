//! Unit tests for the parent module.
use super::*;

/// A terrain point `id` at world (`x`, `z`) with `height_m` and `radius_m`.
fn point(id: &str, x: f64, z: f64, height_m: f64, radius_m: f64) -> TerrainPoint {
    TerrainPoint {
        id: id.to_owned(),
        x,
        z,
        height_m,
        radius_m,
    }
}

#[test]
fn every_error_has_a_distinct_message() {
    // Each case names its limit and no two read the same.
    let all = [
        LandformError::BadPosition,
        LandformError::BadHeight,
        LandformError::BadRadius,
    ];
    let texts: Vec<String> = all.iter().map(ToString::to_string).collect();
    assert!(texts[0].contains("50000"));
    assert!(texts[1].contains("500"));
    assert!(texts[2].contains("10") && texts[2].contains("2000"));
    for (i, t) in texts.iter().enumerate() {
        assert!(texts[i + 1..].iter().all(|o| o != t), "duplicate: {t}");
    }
}

#[test]
fn plan_turns_world_z_into_north() {
    // World Z points south, so the plan's north is -z.
    assert_eq!(point("t1", 75.0, -150.0, 6.0, 40.0).plan(), (75.0, 150.0));
}

#[test]
fn a_radius_under_the_pointed_limit_is_pointed() {
    // Below the limit, at it and above it; a point's other values do not matter.
    assert!(point("t1", 0.0, 0.0, 1.0, POINTED_RADIUS_M - 1.0).is_pointed());
    assert!(!point("t1", 0.0, 0.0, 1.0, POINTED_RADIUS_M).is_pointed());
    assert!(!point("t1", 0.0, 0.0, 1.0, MAX_RADIUS_M).is_pointed());
    // The smallest allowed radius is pointed, and so is the default of a new point.
    assert!(point("t1", 0.0, 0.0, 1.0, MIN_RADIUS_M).is_pointed());
    assert!(!point("t1", 0.0, 0.0, 1.0, f64::NAN).is_pointed());
}

#[test]
fn check_accepts_sane_points_and_names_the_first_bad_value() {
    // A good point, then one bad value at a time, including NaN.
    assert_eq!(point("t1", 75.0, -150.0, 6.0, 40.0).check(), Ok(()));
    let bad_x = point("t1", f64::NAN, 0.0, 1.0, 40.0);
    assert_eq!(bad_x.check(), Err(LandformError::BadPosition));
    let far_z = point("t1", 0.0, MAX_COORDINATE_M * 2.0, 1.0, 40.0);
    assert_eq!(far_z.check(), Err(LandformError::BadPosition));
    let tall = point("t1", 0.0, 0.0, MAX_TERRAIN_HEIGHT_M + 1.0, 40.0);
    assert_eq!(tall.check(), Err(LandformError::BadHeight));
    let small = point("t1", 0.0, 0.0, 1.0, MIN_RADIUS_M / 2.0);
    assert_eq!(small.check(), Err(LandformError::BadRadius));
    let huge = point("t1", 0.0, 0.0, 1.0, f64::INFINITY);
    assert_eq!(huge.check(), Err(LandformError::BadRadius));
    // The limits themselves are allowed.
    let edge = point(
        "t1",
        MAX_COORDINATE_M,
        -MAX_COORDINATE_M,
        -MAX_TERRAIN_HEIGHT_M,
        MIN_RADIUS_M,
    );
    assert_eq!(edge.check(), Ok(()));
}

#[test]
fn falloff_is_one_at_the_point_and_zero_at_the_radius() {
    // Full height at the centre, half way at half a radius, nothing at or past one radius.
    assert_eq!(falloff(0.0), 1.0);
    assert!((falloff(0.5) - 0.5).abs() < 1e-12);
    assert_eq!(falloff(1.0), 0.0);
    assert_eq!(falloff(3.0), 0.0);
    // It only ever falls.
    let samples: Vec<f64> = (0..=20).map(|i| falloff(f64::from(i) / 20.0)).collect();
    assert!(samples.windows(2).all(|w| w[1] <= w[0]));
}

#[test]
fn bump_is_round_and_ends_at_the_radius() {
    // The same distance in any direction gives the same height.
    let hill = point("t1", 10.0, -20.0, 6.0, 40.0);
    let centre = hill.plan();
    assert_eq!(hill.bump_at(centre), 6.0);
    let east = hill.bump_at((centre.0 + 20.0, centre.1));
    let north = hill.bump_at((centre.0, centre.1 + 20.0));
    assert!((east - 3.0).abs() < 1e-12);
    assert!((east - north).abs() < 1e-12);
    assert_eq!(hill.bump_at((centre.0 + 40.0, centre.1)), 0.0);
    // A negative height digs a hollow.
    let hollow = point("t2", 0.0, 0.0, -2.0, 10.0);
    assert_eq!(hollow.bump_at((0.0, 0.0)), -2.0);
}

#[test]
fn landform_sums_every_bump_on_the_base() {
    // Two overlapping hills add up; far away only the base is left.
    let points = [
        point("t1", 0.0, 0.0, 4.0, 40.0),
        point("t2", 20.0, 0.0, 2.0, 40.0),
    ];
    let land = Landform::new(&points);
    assert_eq!(land.base_m, DEFAULT_BASE_HEIGHT_M);
    let between = (10.0, 0.0);
    let expected = points[0].bump_at(between) + points[1].bump_at(between);
    assert!((land.height_at(between) - expected).abs() < 1e-12);
    assert_eq!(land.height_at((500.0, 500.0)), DEFAULT_BASE_HEIGHT_M);
    // A raised base lifts everything.
    let raised = Landform {
        base_m: 3.0,
        ..Landform::new(&points)
    };
    assert!((raised.height_at(between) - expected - 3.0).abs() < 1e-12);
}

#[test]
fn check_points_refuses_too_many_repeats_and_bad_values() {
    // A good list passes.
    let good = vec![
        point("t1", 0.0, 0.0, 1.0, 40.0),
        point("t2", 9.0, 9.0, 1.0, 40.0),
    ];
    assert_eq!(check_points(&good), Ok(()));
    // Repeated or empty ids.
    let twice = vec![good[0].clone(), good[0].clone()];
    assert!(check_points(&twice).unwrap_err().contains("unique"));
    let empty = vec![point("", 0.0, 0.0, 1.0, 40.0)];
    assert!(check_points(&empty).unwrap_err().contains("unique"));
    // Too many.
    let many: Vec<TerrainPoint> = (0..=MAX_TERRAIN_POINTS)
        .map(|i| point(&format!("t{i}"), 0.0, 0.0, 1.0, 40.0))
        .collect();
    assert!(check_points(&many).unwrap_err().contains("256"));
    // A bad value names the problem.
    let bad = vec![point("t1", 0.0, 0.0, 1.0, 1.0)];
    assert!(check_points(&bad).unwrap_err().contains("radius"));
}

#[test]
fn serde_uses_the_designs_field_names() {
    // The design's JSON example reads, and writes back with the same names.
    let text = r#"{ "id": "t1", "x": 75.0, "z": -150.0, "heightM": 6.0, "radiusM": 40.0 }"#;
    let read: TerrainPoint = serde_json::from_str(text).unwrap();
    assert_eq!(read, point("t1", 75.0, -150.0, 6.0, 40.0));
    let written = serde_json::to_value(&read).unwrap();
    assert_eq!(written["heightM"], 6.0);
    assert_eq!(written["radiusM"], 40.0);
}

#[test]
fn the_height_range_spans_every_hill_and_hollow() {
    let points = [
        point("t1", 0.0, 0.0, 12.0, 50.0),
        point("t2", 90.0, 0.0, -4.0, 50.0),
        point("t3", 0.0, 90.0, 5.0, 50.0),
    ];
    assert_eq!(Landform::new(&points).height_range(), (-4.0, 17.0));
    assert_eq!(Landform::new(&[]).height_range(), (0.0, 0.0));
}

#[test]
fn relief_adds_to_the_height_and_widens_the_range() {
    // The relief adds its own height everywhere and its bound to both ends of the range.
    let relief = Relief::default();
    let land = Landform::new(&[]).with_relief(Some(relief));
    let p = (123.0, -45.0);
    assert!((land.height_at(p) - relief.height_at(p)).abs() < 1e-12);
    let bound = relief.bound_m();
    assert_eq!(land.height_range(), (-bound, bound));
    assert_eq!(land.with_relief(None).height_range(), (0.0, 0.0));
}

#[test]
fn imported_ground_takes_the_planes_place() {
    // A ramp of real ground, 0 m at x = 0 after the datum, plus a terrain point on top.
    use std::sync::Arc;
    let heights: Vec<f32> = (0..5)
        .flat_map(|_| (0..5).map(|c| 200.0 + c as f32))
        .collect();
    let ground = crate::ground::ImportedGround {
        source: "ramp.tif".to_owned(),
        datum_m: 202.0,
        shift: (0.0, 0.0),
        grid: Arc::new(crate::ground::HeightGrid::from_heights(
            (-20.0, -20.0),
            10.0,
            (5, 5),
            &heights,
        )),
    };
    let points = [point("t1", 0.0, 0.0, 3.0, 50.0)];
    let land = Landform::new(&points).with_imported(Some(&ground));
    assert!((land.height_at((0.0, 0.0)) - 3.0).abs() < 1e-3);
    assert!((land.height_at((5.0, 100.0)) - 0.5).abs() < 1e-3);
    let (low, high) = land.height_range();
    assert!(low <= -2.0 && high >= 5.0);
    assert_eq!(land.with_imported(None).height_range(), (0.0, 3.0));
}
