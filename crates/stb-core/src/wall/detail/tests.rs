//! Unit tests for the parent module.
use super::*;

/// Sections of a wall along +x, `length` m, 1 m apart, `width` m across, on the level.
fn straight(length: usize, width: f64) -> Vec<WallSection> {
    (0..=length)
        .map(|i| WallSection {
            near: Vec3::new(i as f64, 0.0, 0.0),
            far: Vec3::new(i as f64, 0.0, width),
            along_m: i as f64,
        })
        .collect()
}

#[test]
fn only_the_barrier_tyres_standoffs_and_crash_have_detail() {
    let with: Vec<WallLook> = WallLook::ALL
        .into_iter()
        .filter(|l| has_detail(*l))
        .collect();
    assert_eq!(
        with,
        [
            WallLook::TyreWall,
            WallLook::Armco,
            WallLook::Standoff,
            WallLook::Crash
        ]
    );
}

#[test]
fn a_box_look_has_no_detail_meshes() {
    let none = detail_meshes(
        WallLook::Concrete,
        &straight(3, 0.6),
        1.0,
        &|_| 0.0,
        1,
        60_000,
    );
    assert!(none.is_none());
}

#[test]
fn too_few_sections_give_an_empty_list() {
    let some = detail_meshes(
        WallLook::Armco,
        &straight(0, 0.3),
        0.93,
        &|_| 0.0,
        1,
        60_000,
    );
    assert_eq!(some.map(|m| m.len()), Some(0));
}

#[test]
fn each_detailed_look_builds_meshes_under_the_limit() {
    for (look, width) in [
        (WallLook::Armco, 0.3),
        (WallLook::TyreWall, 2.0),
        (WallLook::Standoff, 0.3),
    ] {
        let meshes =
            detail_meshes(look, &straight(20, width), 1.0, &|_| 0.0, 4, 5_000).unwrap_or_default();
        assert!(!meshes.is_empty());
        assert!(
            meshes
                .iter()
                .all(|m| m.material == 4 && m.vertices.len() <= 5_000)
        );
    }
}
