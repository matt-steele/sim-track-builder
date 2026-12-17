"""Road meshes for the kn5: vertex layout, normals, tangents, UVs and chunk nodes.

Covers FR-12 (the writer's input) and NFR-7 (AC1 limits, Y up, metres).
"""

import numpy as np

from stb_plus.build import chunk_node_name, road_grid, road_group
from stb_plus.build.kn5_road import (
    MACRO_SPAN_M,
    MACRO_U_OFFSET_M,
    bounding_sphere,
    continuous_s,
    mesh_vertices,
    quads_to_triangles,
    road_uvs,
    vertex_normals,
    vertex_tangents,
)
from stb_plus.build.road import RoadGrid
from stb_plus.core import MAX_MESH_VERTICES, NODE_DUMMY, NODE_MESH
from test_build_road import straight_document

SQUARE = np.array([[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 0.0, 0.0]])
"""A unit square in the x-z plane, wound so its normal points up (+Y)."""


def test_quads_split_into_two_triangles_keeping_winding():
    triangles = quads_to_triangles(np.array([[0, 1, 2, 3]]))
    assert triangles.tolist() == [[0, 1, 2], [0, 2, 3]]
    normals = vertex_normals(SQUARE, triangles)
    assert np.allclose(normals, [0.0, 1.0, 0.0])


def test_normals_average_by_area_and_zero_stays_zero():
    positions = np.vstack([SQUARE, [[5.0, 5.0, 5.0]]])
    normals = vertex_normals(positions, np.array([[0, 1, 2]]))
    assert np.allclose(normals[0], [0.0, 1.0, 0.0])
    assert np.allclose(normals[4], 0.0)


def test_tangents_follow_increasing_u_and_are_perpendicular():
    triangles = np.array([[0, 1, 2], [0, 2, 3]])
    uvs = SQUARE[:, [0, 2]]  # u along x, v along z
    normals = vertex_normals(SQUARE, triangles)
    tangents = vertex_tangents(SQUARE, uvs, normals, triangles)
    assert np.allclose(tangents, [1.0, 0.0, 0.0])
    flat = vertex_tangents(SQUARE, np.zeros((4, 2)), normals, triangles)
    assert np.allclose(flat, 0.0)


def test_mesh_vertices_pack_eleven_float32s():
    triangles = np.array([[0, 1, 2], [0, 2, 3]])
    vertices = mesh_vertices(SQUARE, SQUARE[:, [0, 2]], triangles)
    assert vertices.dtype == np.float32
    assert vertices.shape == (4, 11)
    assert np.allclose(vertices[0], [0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0])


def test_bounding_sphere_holds_every_point():
    x, y, z, radius = bounding_sphere(SQUARE)
    assert (x, y, z) == (0.5, 0.0, 0.5)
    assert np.isclose(radius, np.sqrt(0.5))
    assert bounding_sphere(np.zeros((0, 3))) == (0.0, 0.0, 0.0, 0.0)


def test_uvs_match_the_editors_road_mapping():
    positions = np.array([[[0.0, 0.0, 0.0], [3.0, 0.0, 4.0]]])
    uvs = road_uvs(positions, np.array([512.0]))
    assert np.allclose(uvs[0, 0], [MACRO_U_OFFSET_M / MACRO_SPAN_M, 0.5])
    assert np.allclose(uvs[0, 1], [(MACRO_U_OFFSET_M + 5.0) / MACRO_SPAN_M, 0.5])


def test_continuous_s_carries_the_lap_past_row_zero():
    positions = np.zeros((3, 3, 3))
    positions[:, :, 2] = [[0.0], [2.0], [4.0]]
    grid = RoadGrid(positions, np.zeros((3, 3, 2)), np.array([0.0, 2.0, 4.0]), closed=True)
    assert continuous_s(grid, np.array([1, 2])).tolist() == [2.0, 4.0]
    assert continuous_s(grid, np.array([1, 2, 0])).tolist() == [2.0, 4.0, 8.0]
    assert continuous_s(grid, np.array([0])).tolist() == [0.0]


def test_road_group_holds_one_valid_mesh_per_chunk():
    grid = road_grid(straight_document(count=150, spacing=2.0))
    group = road_group(grid, material_id=3)
    assert group.kind == NODE_DUMMY
    assert np.array_equal(group.matrix, np.identity(4))
    assert [c.name for c in group.children] == [chunk_node_name(0), chunk_node_name(1)]
    for child in group.children:
        assert child.kind == NODE_MESH
        mesh = child.mesh
        assert mesh.material_id == 3
        assert (mesh.visible, mesh.renderable, mesh.cast_shadows) == (True, True, False)
        assert len(mesh.vertices) <= MAX_MESH_VERTICES
        assert int(mesh.indices.max()) < len(mesh.vertices)
        assert np.all(mesh.vertices[:, 4] > 0.99)  # flat road: normals straight up
