"""Procedural shapes, merging per kind per chunk, the output check and the one-call run
(T-40; FR-8, NFR-8)."""

from dataclasses import replace

import numpy as np
import pytest

from scatter_site import rule, settings, site
from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.scatter import (
    ScatterMesh,
    build_scatter,
    group_name,
    load_scatter_pack,
    make_shape,
    merge,
    place,
    scatter_problems,
)
from stb_plus.scatter.merge import _parts
from stb_plus.scatter.shapes import faceted, icosphere


def shapes_of(placement, tile_m):
    """The procedural variants of `placement`'s rule."""
    rule = placement.rule
    return [make_shape(rule.shape, v, tile_m) for v in range(rule.variants)]


@pytest.mark.parametrize("shape", ["rock", "shrub", "grass"])
def test_shapes_are_small_deterministic_and_stand_on_their_base(shape):
    first, again = make_shape(shape, 1, 2.0), make_shape(shape, 1, 2.0)
    np.testing.assert_array_equal(first.positions, again.positions)
    other = make_shape(shape, 2, 2.0)
    assert not np.array_equal(first.positions, other.positions)
    assert len(first.triangles) <= 160
    assert first.triangles.max() < len(first.positions)
    assert first.uvs.shape == (len(first.positions), 2)
    assert first.positions[:, 1].max() > 0.1
    assert np.abs(first.positions[:, [0, 2]]).max() < 1.5  # inside the rules' radius


def test_unknown_shapes_are_refused():
    with pytest.raises(ValueError, match="tree"):
        make_shape("tree", 0, 1.0)


def test_icosphere_faces_point_outwards_and_split_shares_midpoints():
    for level, (vertices, faces) in enumerate([(12, 20), (42, 80)]):
        points, triangles = icosphere(level)
        assert (len(points), len(triangles)) == (vertices, faces)
        corners = points[triangles]
        normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
        assert (np.einsum("ij,ij->i", normal, corners.mean(axis=1)) > 0).all()
        assert np.allclose(np.linalg.norm(points, axis=1), 1.0)


def test_faceted_gives_each_triangle_its_own_corners_and_box_uvs():
    points = np.array([[0, 0, 0], [2, 0, 0], [0, 0, 2], [0, 2, 0]], dtype=float)
    shape = faceted(points, np.array([[0, 2, 1], [0, 1, 3]]), 2.0)
    assert len(shape.positions) == 6
    # The level face projects onto x and z; the upright one onto x and y.
    assert shape.uvs[:3].tolist() == [[0, 0], [0, 1], [1, 0]]
    assert shape.uvs[3:].tolist() == [[0, 0], [1, 0], [0, 1]]


def test_grass_blades_are_drawn_from_both_sides():
    blade = make_shape("grass", 0, 1.0)
    front, back = blade.triangles[0:3], blade.triangles[3:6]
    np.testing.assert_array_equal(blade.positions[front[:, ::-1]], blade.positions[back])


def test_merge_makes_one_mesh_per_chunk_and_moves_each_instance():
    placed = place(settings(rule(kind="rock", shape="rock")), site())[0]
    meshes = merge(placed, shapes_of(placed, 2.0))
    assert [m.chunk for m in meshes] == sorted(set(placed.chunk.tolist()))
    assert meshes[0].name == "polish_scatter_rock_000"
    assert sum(m.instances for m in meshes) == len(placed.positions)
    assert group_name("rock") == "polish_scatter_rock"
    # Every instance's vertices sit round its base point, scaled.
    first = meshes[0]
    shape = make_shape("rock", int(placed.variant[placed.chunk == first.chunk][0]), 2.0)
    base = placed.positions[placed.chunk == first.chunk][0]
    near = first.positions[: len(shape.positions)] - base
    assert np.linalg.norm(near[:, [0, 2]], axis=1).max() <= 1.5
    assert first.lod_out_m == 100.0


def test_a_chunk_too_big_for_one_mesh_is_cut_at_whole_instances():
    shapes = [make_shape("rock", 0, 1.0)]
    size = len(shapes[0].positions)
    count = MAX_MESH_VERTICES // size + 5
    parts = _parts(np.arange(count), np.zeros(count, dtype=np.int64), shapes)
    assert [len(p) for p in parts] == [MAX_MESH_VERTICES // size, 5]
    placed = place(settings(rule(kind="rock", shape="rock", variants=1)), site())[0]
    many = replace(placed, chunk=np.zeros(len(placed.chunk), dtype=np.int64))
    tiled = replace(
        many,
        positions=np.repeat(many.positions, 30, axis=0),
        yaw=np.repeat(many.yaw, 30),
        scale=np.repeat(many.scale, 30),
        variant=np.repeat(many.variant, 30),
        chunk=np.repeat(many.chunk, 30),
    )
    meshes = merge(tiled, shapes_of(tiled, 1.0))
    assert len(meshes) >= 2
    assert meshes[1].name == "polish_scatter_rock_000_1"
    assert max(len(m.positions) for m in meshes) <= MAX_MESH_VERTICES


def test_the_check_flags_vertices_over_keep_out_and_oversized_meshes():
    road_mesh = ScatterMesh(
        "bad", "rock", "rock", 0, 10.0, 1,
        np.array([[0.0, 0.0, 0.0], [0.0, 0.0, 30.0]]), np.array([[0, 1, 0]]), np.zeros((2, 2)),
    )  # fmt: skip
    problems = scatter_problems([road_mesh], site().keepout)
    assert problems == ["scatter mesh bad: 1 vertices over keep-out surfaces"]
    big = replace(road_mesh, positions=np.full((MAX_MESH_VERTICES + 1, 3), 50.0))
    assert scatter_problems([big], site().keepout) == [
        f"scatter mesh bad: {MAX_MESH_VERTICES + 1} vertices"
    ]


def test_the_check_fails_a_scatter_placed_without_clearance():
    # Known-bad: no clearance and a footprint far smaller than the shape lets rocks
    # overhang the road edge; the check must catch it.
    bad = settings(rule(kind="rock", shape="rock", radius_m=0.0, edge_m=(0.0, 3.0)))
    bad = replace(bad, clearance_m=0.0)
    placed = place(bad, site())[0]
    meshes = merge(placed, shapes_of(placed, 1.0))
    assert scatter_problems(meshes, site().keepout)
    fine = place(settings(rule(kind="rock", shape="rock", radius_m=1.4)), site())[0]
    good = merge(fine, shapes_of(fine, 1.0))
    assert scatter_problems(good, site().keepout) == []


def test_build_scatter_places_and_merges_every_rule_of_the_pack():
    pack = load_scatter_pack()
    built = build_scatter(pack, site())
    assert set(built.counts) == {"grass", "shrub", "rock", "boulder", "tree"}
    assert built.counts["tree"] == 0  # band trees: the synthetic site has no bands
    assert built.counts["grass"] > 0
    assert sum(m.instances for m in built.meshes) == sum(built.counts.values())
    assert built.problems() == []


def test_merged_normals_turn_with_each_instance():
    placed = place(settings(rule(kind="rock", shape="rock", variants=1)), site())[0]
    shape = make_shape("rock", 0, 1.0)
    east = np.tile([1.0, 0.0, 0.0], (len(shape.positions), 1))
    meshes = merge(placed, [replace(shape, normals=east)])
    first = meshes[0]
    yaw = placed.yaw[placed.chunk == first.chunk][0]
    np.testing.assert_allclose(first.normals[0], [np.cos(yaw), 0.0, np.sin(yaw)], atol=1e-12)
    assert merge(placed, [shape])[0].normals is None
