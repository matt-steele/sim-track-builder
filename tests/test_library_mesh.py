"""Library mesh primitives (T-45; FR-25, NFR-7): faces point outward, parts merge cleanly."""

import numpy as np
import pytest

from stb_plus.library.mesh import (
    UV_METRES,
    UV_PANEL,
    Upright,
    box,
    cap,
    circle,
    merged,
    moved,
    prism,
    quad,
    sign_quad,
)


def face_normals(mesh):
    corners = mesh.positions[mesh.triangles]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    return normal / np.linalg.norm(normal, axis=1, keepdims=True)


def assert_outward(meshes, inside):
    for mesh in meshes:
        centres = mesh.positions[mesh.triangles].mean(axis=1)
        assert np.all(np.sum(face_normals(mesh) * (centres - inside), axis=1) > 0)


def test_quad_faces_the_way_its_corners_turn():
    corners = np.array([[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]], dtype=float)
    mesh = quad(corners, (2.0, 3.0), "m", UV_PANEL)
    assert np.allclose(mesh.normals, [0, 0, 1])
    assert np.allclose(face_normals(mesh), [0, 0, 1])
    assert mesh.uvs.max(axis=0).tolist() == [2.0, 3.0]
    assert mesh.triangle_count == 2


def test_box_faces_point_outward_with_metre_uvs():
    meshes = box((2.0, 1.0, 4.0), (1.0, 0.5, 0.0), "m")
    assert len(meshes) == 6
    assert_outward(meshes, np.array([1.0, 0.5, 0.0]))
    for mesh in meshes:
        assert np.allclose(face_normals(mesh), mesh.normals[0])
        assert mesh.uv_space == UV_METRES
    top = meshes[4]
    assert np.allclose(top.normals, [0, 1, 0])
    assert sorted(top.uvs.max(axis=0).tolist()) == [2.0, 4.0]


def test_circle_runs_anticlockwise_seen_from_above():
    ring = circle(1.0, 4, (5.0, 0.0))
    assert np.allclose(ring, [[6, 0], [5, -1], [4, 0], [5, 1]])


def test_prism_sides_face_out_and_the_cap_faces_up():
    meshes = prism(circle(0.5, 8), Upright(0.0, 2.0), "m")
    assert len(meshes) == 9
    assert_outward(meshes[:-1], np.array([0.0, 1.0, 0.0]))
    assert np.allclose(face_normals(meshes[-1]), [0, 1, 0])
    assert meshes[3].uvs[:, 0].max() == pytest.approx(4 * 2 * 0.5 * np.sin(np.pi / 8), rel=1e-6)


def test_smooth_prism_normals_point_out_from_the_centre_and_taper_narrows_the_top():
    smooth = prism(circle(0.5, 6), Upright(0.0, 1.0, smooth=True), "m")
    side = smooth[0]
    spoke = side.positions[:, [0, 2]] / np.linalg.norm(side.positions[:, [0, 2]], axis=1)[:, None]
    assert np.allclose(side.normals[:, [0, 2]], spoke)
    tapered = prism(circle(1.0, 6), Upright(0.0, 1.0, taper=0.5), "m")
    top = tapered[-1].positions
    assert np.allclose(np.hypot(top[1:, 0], top[1:, 2]), 0.5)
    assert_outward(tapered[:-1], np.array([0.0, 0.5, 0.0]))


def test_cap_fans_upward():
    mesh = cap(circle(1.0, 5), 3.0, "m")
    assert np.allclose(face_normals(mesh), [0, 1, 0])
    assert np.all(mesh.positions[:, 1] == 3.0)


def test_moved_turns_anticlockwise_from_above_then_shifts():
    mesh = quad(
        np.array([[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]], float), (1, 1), "m", UV_PANEL
    )
    [turned] = moved([mesh], (10.0, 0.0, 0.0), np.pi / 2)
    assert np.allclose(turned.positions[1], [10.0, 0.0, -1.0])
    assert np.allclose(turned.normals[0], [1.0, 0.0, 0.0])


def test_merged_joins_by_material_and_offsets_triangles():
    parts = (
        box((1, 1, 1), (0, 0, 0), "a")
        + box((1, 1, 1), (3, 0, 0), "b")
        + box((1, 1, 1), (6, 0, 0), "a")
    )
    out = merged(parts)
    assert [m.material for m in out] == ["a", "b"]
    assert len(out[0].positions) == 48
    assert out[0].triangles.max() == 47
    assert out[0].positions.dtype == np.float32
    assert out[0].triangle_count == 24


def test_sign_quad_faces_minus_z_with_panel_uvs():
    mesh = sign_quad((2.0, 1.0), (0.0, 1.0, -0.5), "s")
    assert np.allclose(face_normals(mesh), [0, 0, -1])
    assert mesh.uv_space == UV_PANEL
    assert mesh.positions[:, 0].min() == -1.0
    # The bottom-left corner seen from the front (x = +1 when looking along +z) has v = 1.
    assert mesh.uvs[0].tolist() == [0.0, 1.0]
    assert mesh.positions[0].tolist() == [1.0, 0.5, -0.5]
