//! Unit tests for the parent module.
use super::*;
use stb_core::math::Vec3;
use stb_core::track::Frame;

/// A tree of `species` at plan point `at`, `height` m tall and `width` m wide.
fn tree(species: TreeSpecies, at: (f64, f64), yaw_rad: f64) -> Tree {
    Tree {
        id: 1,
        species,
        at,
        base_m: 7.0,
        height_m: 10.0,
        width_m: 4.0,
        yaw_rad,
    }
}

/// Where `transform` puts unit-mesh point `p`.
fn apply(transform: &[f32; TRANSFORM_FLOATS], p: [f32; 3]) -> [f32; 3] {
    let row = |r: usize| {
        let m = &transform[r * 4..r * 4 + 4];
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3]
    };
    [row(0), row(1), row(2)]
}

#[test]
fn the_card_mesh_is_a_unit_tree_drawn_from_both_sides() {
    // Its foot is on the origin and its top 1 m up, and every triangle comes twice.
    let arrays = tree_card_arrays(TreeSpecies::Pine);
    let ys: Vec<f32> = arrays.positions.iter().map(|p| p[1]).collect();
    let (lo, hi) = ys
        .iter()
        .fold((f32::MAX, f32::MIN), |(a, b), y| (a.min(*y), b.max(*y)));
    assert!(lo.abs() < 1e-5 && (hi - 1.0).abs() < 1e-5, "{lo} {hi}");
    let half = arrays.indices.len() / 2;
    assert_eq!(arrays.indices.len() % 6, 0);
    let (front, back) = arrays.indices.split_at(half);
    for (f, b) in front.chunks(3).zip(back.chunks(3)) {
        assert_eq!([f[0], f[2], f[1]], [b[0], b[1], b[2]]);
    }
    assert_eq!(arrays.normals.len(), arrays.positions.len());
    assert_eq!(arrays.uvs.len(), arrays.positions.len());
}

#[test]
fn a_transform_places_the_unit_tree_as_the_export_builds_it() {
    // The unit mesh moved by the transform matches the export's own tree vertex by vertex.
    let t = tree(TreeSpecies::Broadleaf, (30.0, 40.0), 0.7);
    let transform = tree_transform(&t, 2.0);
    let unit = tree_card_arrays(t.species);
    let (mut vertices, mut indices) = (Vec::new(), Vec::new());
    add_tree(&t, 2.0, &mut vertices, &mut indices);
    for (u, v) in unit.positions.iter().zip(&vertices) {
        let placed = apply(&transform, *u);
        for axis in 0..3 {
            assert!(
                (placed[axis] - v.position[axis]).abs() < 1e-3,
                "{placed:?} {:?}",
                v.position
            );
        }
    }
}

#[test]
fn transforms_are_per_species_and_stand_on_the_shown_ground() {
    // Before any ground a tree stands on its guessed base; then on the level road's ground.
    let mut s = TerrainSession::default();
    s.set_trees(vec![
        tree(TreeSpecies::Pine, (10.0, 0.0), 0.0),
        tree(TreeSpecies::Shrub, (20.0, 0.0), 0.0),
        tree(TreeSpecies::Pine, (30.0, 0.0), 0.0),
    ]);
    assert_eq!(s.tree_count(), 3);
    let pines = s.tree_transforms(TreeSpecies::Pine);
    assert_eq!(pines.len(), 2 * TRANSFORM_FLOATS);
    assert!(s.tree_transforms(TreeSpecies::Cypress).is_empty());
    assert!((f64::from(pines[7]) - (7.0 - TREE_SINK_M)).abs() < 1e-4);
    let frames: Vec<_> = (0..=20)
        .map(|i| {
            let x = f64::from(i) * 10.0;
            Frame::flat(
                Vec3::new(x, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                x,
                5.0,
                5.0,
            )
        })
        .collect();
    s.set_road(&frames, false).unwrap();
    let on_ground = s.tree_transforms(TreeSpecies::Shrub);
    assert!(on_ground[7] < 1.0, "foot at {}", on_ground[7]);
    s.set_trees(Vec::new());
    assert!(s.tree_transforms(TreeSpecies::Pine).is_empty());
}
