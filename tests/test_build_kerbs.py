"""Visual kerbs on the road's rows, laid on the KERB physics (T-29; FR-7, FR-5, NFR-7)."""

import itertools

import numpy as np
import pytest

from stb_plus.build import conform, road_grid
from stb_plus.build import edge_mesh as edge_mesh_module
from stb_plus.build.edge_frames import track_of
from stb_plus.build.edge_mesh import EDGE_CHUNK_M, MeshName, grid_triangles, strip_meshes
from stb_plus.build.kerbs import (
    KERB_COLUMNS,
    KERB_MATERIAL,
    KERB_SKIRT_M,
    KERB_TAPER_M,
    KerbInputs,
    build_kerbs,
    design_heights,
    kerb_meshes,
    lay_on,
    steps_inward,
    taper,
    top_gap,
    uvs_for,
    with_skirt,
)
from stb_plus.core import SurfaceIndex
from test_build_edge_frames import circle_document, straight_document


def plane(height=lambda x, z: 1.0 + 0.0 * x, extent=(-500.0, 500.0), step=50.0):
    """A SurfaceIndex over a grid of triangles whose corners sit at `height(x, z)`."""
    ticks = np.arange(extent[0], extent[1] + step, step)
    triangles = []
    for x0, x1 in itertools.pairwise(ticks):
        for z0, z1 in itertools.pairwise(ticks):
            corners = [(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
            p = [[x, height(x, z), z] for x, z in corners]
            triangles += [[p[0], p[1], p[2]], [p[0], p[2], p[3]]]
    return SurfaceIndex(np.array(triangles), cell_m=step)


def kerb(**extra):
    base = {
        "id": "k1",
        "side": "left",
        "profile": "rounded",
        "widthM": 1.2,
        "heightM": 0.05,
        "sRange": [1.0, 9.0],
    }
    return base | extra


def inputs_for(document, surface=None, columns=5):
    """Kerb inputs over the road conformed to `surface` (default: level at y = 1)."""
    surface = surface or plane()
    grid, _ = conform(road_grid(document, columns=columns), surface)
    return KerbInputs(track_of(document), grid, surface, 0.01)


def ground():
    """A level surface at y = 0, where the circle documents lie."""
    return plane(lambda x, z: 0.0 * x)


def face_normals(mesh):
    corners = mesh.positions[mesh.triangles]
    return np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])


def test_design_heights_for_each_profile_and_refuses_others():
    t = np.array([0.0, 0.5, 1.0])
    assert design_heights("flat", t, 0.1).tolist() == [0, 0, 0]
    assert design_heights("ramp", t, 0.1).tolist() == pytest.approx([0, 0.05, 0.1])
    assert design_heights("rounded", t, 0.1) == pytest.approx([0, 0.1, 0])
    with pytest.raises(ValueError, match="unknown kerb profile"):
        design_heights("sawtooth", t, 0.1)


def test_taper_narrows_to_nothing_at_both_ends():
    s = np.array([0.0, 1.0, 2.0, 5.0, 8.0, 9.0, 10.0])
    widths = taper(s, 1.2)
    assert widths[0] == 0.0
    assert widths[-1] == 0.0
    assert widths[1] == pytest.approx(1.2 / KERB_TAPER_M)
    assert widths[3] == pytest.approx(1.2)


def test_left_kerb_shares_the_road_edge_and_sits_on_the_surface():
    document = straight_document()
    surface = plane(lambda x, z: 1.0 - 0.1 * z)
    inputs = inputs_for(document, surface)
    built = kerb_meshes(kerb(), inputs)
    assert built is not None
    meshes, stats = built
    (mesh,) = meshes
    assert mesh.material == KERB_MATERIAL
    assert mesh.name == "polish_kerb_k1_0"
    columns = KERB_COLUMNS + 1
    rows = mesh.positions.reshape(-1, columns, 3)
    # Inner column: the road's left edge (last grid column) on rows 1 to 4, exactly.
    assert np.array_equal(rows[1:5, 0], inputs.road.positions[1:5, -1])
    # The top lies on the surface; the skirt hangs below the outer edge.
    top = rows[1:-1, 1:KERB_COLUMNS].reshape(-1, 3)
    assert top[:, 1] == pytest.approx(1.0 - 0.1 * top[:, 2])
    assert rows[:, -1, 1] == pytest.approx(rows[:, -2, 1] - KERB_SKIRT_M)
    assert stats[0] < 1e-9
    assert stats[1] == 0


def test_kerb_faces_point_up_or_outward_on_both_sides():
    document = straight_document()
    for side, out_z in (("left", -1.0), ("right", 1.0)):
        (mesh,), _ = kerb_meshes(kerb(side=side), inputs_for(document))
        normals = face_normals(mesh)
        big = np.linalg.norm(normals, axis=1) > 1e-9
        # Top faces point up; skirt faces point away from the road.
        assert np.all((normals[big, 1] > 0) | (normals[big, 2] * out_z > 0))


def test_right_kerb_starts_from_the_right_road_edge():
    document = straight_document()
    inputs = inputs_for(document)
    (mesh,), _ = kerb_meshes(kerb(side="right"), inputs)
    rows = mesh.positions.reshape(-1, KERB_COLUMNS + 1, 3)
    # Columns run outer to inner on the right, so the road edge is the last column.
    assert np.array_equal(rows[1:5, -1], inputs.road.positions[1:5, 0])


def test_kerb_uvs_are_metres_across_and_along():
    # T-36: u across from the road edge (narrowing with the taper), v the distance along.
    uvs = uvs_for(np.array([2.0, 4.0]), np.array([1.0, 0.5]), 3)
    assert uvs[:, :, 0].tolist() == [[0.0, 0.5, 1.0], [0.0, 0.25, 0.5]]
    assert uvs[:, :, 1].tolist() == [[2.0] * 3, [4.0] * 3]


def test_with_skirt_adds_a_lower_copy_of_the_outer_column():
    points = np.zeros((2, 3, 3))
    points[:, 2, 1] = 1.0
    uvs = np.zeros((2, 3, 2))
    skirted, skirt_uvs = with_skirt(points, uvs)
    assert skirted.shape == (2, 4, 3)
    assert skirted[:, 3, 1].tolist() == [1.0 - KERB_SKIRT_M] * 2
    assert skirt_uvs.shape == (2, 4, 2)


def test_lay_on_steps_in_where_the_outer_edge_overhangs_the_surface():
    # The surface stops at z = -5.05: the outer kerb edge at z = -6.2 has none under it,
    # a vertex 3 cm past the end steps in, and one far out keeps its height.
    surface = plane(extent=(-5.05, 10.0), step=0.5)
    points = np.array([[[0.0, 1.0, -5.0], [0.0, 1.3, -5.08], [0.0, 1.3, -6.2]]])
    misses, pulled = lay_on(points, surface)
    assert (misses, pulled) == (1, 1)
    assert points[0, 1].tolist() == pytest.approx([0.0, 1.0, -5.05], abs=1e-6)
    assert points[0, 2, 1] == 1.3


def test_steps_inward_gives_nan_at_zero_length_or_beyond_reach():
    # FR-5, T-72: the batched search finds nothing for a point on its own target or one
    # farther out than the reach, and finds the surface for one just past its edge.
    surface = plane(extent=(0.0, 1.0), step=1.0)
    points = np.array([[5.0, 0.0, 0.5], [5.0, 0.0, 0.5], [1.03, 0.0, 0.5]])
    towards = np.array([[5.0, 0.0, 0.5], [0.5, 0.0, 0.5], [0.5, 0.0, 0.5]])
    found = steps_inward(surface, points, towards)
    assert np.isnan(found[:2]).all()
    assert found[2].tolist() == pytest.approx([1.0, 1.0, 0.5], abs=1e-9)


def test_steps_inward_of_no_points_is_empty():
    surface = plane(extent=(0.0, 1.0), step=1.0)
    assert steps_inward(surface, np.zeros((0, 3)), np.zeros((0, 3))).shape == (0, 3)


def test_a_kerb_under_a_bridge_stays_on_the_lower_kerb():
    # Regression for T-69: a kerb under a deck 8.6 m up keeps to its own level.
    low, high = plane(extent=(0.0, 10.0), step=1.0), plane(lambda x, z: 9.6 + 0.0 * x)
    surface = SurfaceIndex(np.concatenate([low.triangles, high.triangles]))
    points = np.array([[[5.0, 1.0, 5.0], [5.0, 1.2, 5.5], [5.0, 1.1, 10.03]]])
    assert lay_on(points, surface) == (0, 1)
    assert points[0, :, 1].tolist() == pytest.approx([1.0, 1.0, 1.0])


def test_lay_on_gives_collapsed_columns_the_inner_point():
    surface = plane(extent=(5.0, 10.0), step=1.0)  # nothing under the points
    points = np.array([[[0.0, 2.0, 0.0], [0.0, 2.3, 0.0], [0.0, 2.4, 0.001]]])
    assert lay_on(points, surface) == (0, 0)
    assert points[0, 1].tolist() == [0.0, 2.0, 0.0]


def test_top_gap_measures_quad_centres():
    surface = plane()
    points = np.array(
        [
            [[0.0, 1.0, 0.0], [0.0, 1.0, 1.0]],
            [[1.0, 1.0, 0.0], [1.0, 1.2, 1.0]],
        ]
    )
    assert top_gap(points, surface) == pytest.approx(0.05)


def test_build_kerbs_reports_and_skips_empty_stretches():
    document = straight_document()
    surface = plane(lambda x, z: 1.0 + 0.0 * x)
    kerbs = [kerb(), kerb(id="k2", side="right"), kerb(id="k3", sRange=[30.0, 40.0])]
    meshes, report = build_kerbs(kerbs, inputs_for(document, surface))
    assert [m.element for m in meshes] == ["k1", "k2"]
    assert (report.kerbs, report.skipped, report.misses) == (2, 1, 0)
    assert report.passed


def test_report_fails_on_a_miss_or_a_gap():
    document = straight_document()
    far = plane(extent=(200.0, 300.0))
    _, report = build_kerbs([kerb()], inputs_for(document, far))
    assert report.misses > 0
    assert not report.passed


def test_kerb_across_the_start_line_runs_on_without_stepping_back():
    document = circle_document(radius=50.0, count=64)
    track = track_of(document)
    meshes, report = build_kerbs(
        [kerb(sRange=[track.lap_m - 10.0, 10.0])], inputs_for(document, ground())
    )
    assert report.passed
    v = meshes[0].uvs[:, 1]
    assert np.all(np.diff(v[:: KERB_COLUMNS + 1]) > 0)


def test_kerb_on_a_bend_tighter_than_its_width_never_turns_inside_out():
    # Extreme input: 6 m radius, kerb inside the bend starting 5 m left of the centreline
    # and 3 m wide, so its far edge would cross the bend's centre.
    document = circle_document(radius=6.0, count=24)
    meshes, report = build_kerbs(
        [kerb(widthM=3.0, profile="flat", sRange=[0.0, 30.0])], inputs_for(document, ground())
    )
    assert report.narrowed > 0
    normals = face_normals(meshes[0])
    big = np.linalg.norm(normals, axis=1) > 1e-9
    top = np.abs(normals[big, 1]) > np.linalg.norm(normals[big][:, [0, 2]], axis=1)
    assert np.all(normals[big][top, 1] > 0)


def test_long_kerbs_split_into_chunks_that_share_their_seam_rows():
    document = straight_document(count=300)
    meshes, _ = build_kerbs([kerb(sRange=[0.0, 590.0])], inputs_for(document))
    assert [m.name for m in meshes] == ["polish_kerb_k1_0", "polish_kerb_k1_1", "polish_kerb_k1_2"]
    first = meshes[0].positions.reshape(-1, KERB_COLUMNS + 1, 3)
    second = meshes[1].positions.reshape(-1, KERB_COLUMNS + 1, 3)
    assert np.array_equal(first[-1], second[0])
    assert first[-1, 0, 0] == pytest.approx(EDGE_CHUNK_M)


def test_strip_meshes_refuse_a_chunk_over_the_vertex_limit(monkeypatch):
    monkeypatch.setattr(edge_mesh_module, "MAX_MESH_VERTICES", 5)
    grid = (np.zeros((3, 2, 3)), np.zeros((3, 2, 2)))
    with pytest.raises(ValueError, match="more than 5 vertices"):
        strip_meshes(MeshName("kerb", "k1"), "kerb", grid, np.array([0.0, 1.0, 2.0]))


def test_mesh_names_and_flipped_triangles():
    assert MeshName("barrier", "w2", "posts").format(1) == "polish_barrier_w2_posts_1"
    plain = grid_triangles(2, 2, flip=False)
    assert grid_triangles(2, 2, flip=True).tolist() == plain[:, ::-1].tolist()
