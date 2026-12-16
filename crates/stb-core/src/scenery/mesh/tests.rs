//! Unit tests for the parent module.
use super::*;
use crate::scenery::TreeSpecies;

/// A 10 m broadleaf, 8 m wide, at plan point `at`.
fn tree(at: (f64, f64)) -> Tree {
    Tree {
        id: 1,
        species: TreeSpecies::Broadleaf,
        at,
        base_m: 0.0,
        height_m: 10.0,
        width_m: 8.0,
        yaw_rad: 0.3,
    }
}

#[test]
fn chunks_split_the_plan_into_squares() {
    assert_eq!(chunk_of((10.0, 10.0)), (0, 0));
    assert_eq!(chunk_of((TREE_CHUNK_M + 1.0, -1.0)), (1, -1));
}

#[test]
fn a_tree_is_a_star_of_cards_standing_on_the_ground() {
    let (mut v, mut i) = (Vec::new(), Vec::new());
    add_tree(&tree((5.0, 7.0)), 2.0, &mut v, &mut i);
    assert_eq!(v.len(), TREE_VERTICES);
    assert_eq!(i.len(), CARDS_PER_TREE * (COLUMNS - 1) * 6);
    // The foot is sunk under the ground, the top is the tree's height above it.
    let lowest = v.iter().map(|x| x.position[1]).fold(f32::MAX, f32::min);
    let highest = v.iter().map(|x| x.position[1]).fold(f32::MIN, f32::max);
    assert!((f64::from(lowest) - (2.0 - TREE_SINK_M)).abs() < 1e-5);
    assert!((f64::from(highest) - 12.0).abs() < 1e-5);
    // Every vertex is within half the width of the trunk, which stands at (5, -7) in the world.
    for x in &v {
        let d = (f64::from(x.position[0]) - 5.0).hypot(f64::from(x.position[2]) + 7.0);
        assert!(d <= 4.0 + 1e-5, "{d}");
        // Normals are unit length and never point down.
        let n = Vec3::new(
            f64::from(x.normal[0]),
            f64::from(x.normal[1]),
            f64::from(x.normal[2]),
        );
        assert!((n.length() - 1.0).abs() < 1e-5 && n.y > 0.0);
    }
}

#[test]
fn texture_coordinates_stay_in_the_species_cell() {
    for species in TreeSpecies::ALL {
        let mut one = tree((0.0, 0.0));
        one.species = species;
        let (mut vertices, mut indices) = (Vec::new(), Vec::new());
        add_tree(&one, 0.0, &mut vertices, &mut indices);
        let (left, top, side) = tree_cell(species);
        for vertex in &vertices {
            let (across, down) = (f64::from(vertex.uv[0]), f64::from(vertex.uv[1]));
            assert!(across > left && across < left + side, "{species:?}");
            assert!(down > top && down < top + side, "{species:?}");
        }
    }
}

#[test]
fn meshes_group_by_chunk_split_at_the_limit_and_skip_trees_off_the_ground() {
    let mut trees: Vec<Tree> = (0..10).map(|k| tree((f64::from(k), 0.0))).collect();
    trees.push(tree((TREE_CHUNK_M * 2.5, 0.0)));
    trees.push(tree((-50.0, 0.0)));
    // The tree at -50 m has no ground under it.
    let ground = |t: &Tree| (t.at.0 >= 0.0).then_some(1.0);
    let meshes = tree_meshes(&trees, &ground, 7, TREE_VERTICES * 4);
    // Ten trees in chunk (0, 0), four to a mesh, then one in chunk (2, 0).
    let chunks: Vec<Chunk> = meshes.iter().map(|(c, _)| *c).collect();
    assert_eq!(chunks, vec![(0, 0), (0, 0), (0, 0), (2, 0)]);
    let total: usize = meshes.iter().map(|(_, m)| m.vertices.len()).sum();
    assert_eq!(total, 11 * TREE_VERTICES);
    for (_, mesh) in &meshes {
        assert!(mesh.vertices.len() <= TREE_VERTICES * 4);
        assert!(mesh.cast_shadows && mesh.visible);
        assert_eq!(mesh.material, 7);
    }
    // A limit under one tree still holds one tree per mesh.
    assert_eq!(tree_meshes(&trees[..2], &ground, 0, 1).len(), 2);
}
