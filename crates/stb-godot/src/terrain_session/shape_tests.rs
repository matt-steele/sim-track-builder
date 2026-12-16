//! Unit tests for a road whose land has its own hold and falloff (T-228).
use super::tests::frames;
use super::*;

#[test]
fn set_road_shaped_holds_the_land_at_road_height_and_a_change_of_shape_refits() {
    // A hill beside the road: a long hold keeps the ground at the road's height further out.
    let hill = [stb_core::ground::TerrainPoint {
        id: "t1".to_owned(),
        x: 100.0,
        z: -60.0,
        height_m: 8.0,
        radius_m: 80.0,
    }];
    let shape = |hold_m| SeamShape {
        hold_m,
        falloff_m: 2.0,
    };
    let at = |s: &TerrainSession| s.shown.as_ref().unwrap().sample(100.0, -30.0);
    let mut cliff = TerrainSession::default();
    cliff.set_land(&hill, &[]);
    let shapes = vec![Some(shape(0.0)); frames(0.0).len()];
    cliff.set_road_shaped(&frames(0.0), false, &shapes).unwrap();
    // The same road with a 40 m hold changes the ground, though the frames are the same.
    let before = at(&cliff);
    let held = vec![Some(shape(40.0)); frames(0.0).len()];
    assert!(
        !cliff
            .set_road_shaped(&frames(0.0), false, &held)
            .unwrap()
            .is_empty()
    );
    assert!(at(&cliff) < before - 0.5, "{} vs {before}", at(&cliff));
    // The same shapes again are skipped.
    assert!(
        cliff
            .set_road_shaped(&frames(0.0), false, &held)
            .unwrap()
            .is_empty()
    );
}
