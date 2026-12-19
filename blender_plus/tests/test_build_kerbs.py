"""Kerb frames for the kerb node group; its kerbs read back and checked (T-29, T-120; FR-5)."""

import itertools
from dataclasses import replace

import numpy as np
import pytest

from stb_plus.build import conform, physics_meshes, road_grid, with_kerbs
from stb_plus.build import edge_mesh as edge_mesh_module
from stb_plus.build.conform import heights_under
from stb_plus.build.edge_frames import track_of
from stb_plus.build.edge_mesh import EDGE_CHUNK_M, MeshName, grid_triangles, strip_meshes
from stb_plus.build.edges import EdgeBuild, world_triangles
from stb_plus.build.kerb_frames import (
    KERB_COLUMNS,
    KERB_CONTRACT,
    KERB_MATERIAL,
    KERB_SKIRT_M,
    KERB_TAPER_M,
    PROFILES,
    KerbPlan,
    frame_of,
    group_values,
    kerb_plan,
    taper,
)
from stb_plus.build.kerbs import KerbRead, KerbReport, fit_kerbs, kerb_meshes, top_gap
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


def road(document, surface=None):
    """The road conformed to `surface` (default: level at y = 1)."""
    grid, _ = conform(road_grid(document, columns=5), surface or plane())
    return grid


def built(frame, surface):
    """What the kerb group makes of `frame` on `surface`, without stepping in (a test double)."""
    t = np.linspace(0.0, 1.0, KERB_COLUMNS)
    points = (
        frame.inner[:, None, :] + frame.out[:, None, :] * (frame.widths[:, None] * t)[..., None]
    )
    heights = heights_under(surface, points[:, 1:].reshape(-1, 3)).reshape(len(points), -1)
    missed = int(np.isnan(heights).sum())
    points[:, 1:, 1] = np.where(np.isnan(heights), points[:, 1:, 1], heights)
    skirt = points[:, -1:].copy()
    skirt[:, :, 1] -= KERB_SKIRT_M
    uvs = np.stack(np.broadcast_arrays(frame.widths[:, None] * t, frame.s[:, None]), axis=2)
    grid = np.concatenate([points, skirt], axis=1)
    return KerbRead(frame.element, grid, np.concatenate([uvs, uvs[:, -1:]], axis=1), missed, 0)


def with_scene_kerbs(plan, package):
    """`plan` with its kerbs as the kerb group would build them on the package's KERB physics."""
    if plan.edges is None or plan.edges.kerb_plan is None:
        return plan
    meshes = physics_meshes(package)
    kerb_physics = [m for m in meshes if m.surface == "KERB"]
    surface = SurfaceIndex(np.concatenate([world_triangles(m) for m in kerb_physics]), 1.0)
    reads = [built(frame, surface) for frame in plan.edges.kerb_plan.frames]
    return replace(plan, edges=with_kerbs(plan.edges, reads, meshes))


def face_normals(mesh):
    corners = mesh.positions[mesh.triangles]
    return np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])


def test_taper_narrows_to_nothing_at_both_ends():
    s = np.array([0.0, 1.0, 2.0, 5.0, 8.0, 9.0, 10.0])
    widths = taper(s, 1.2)
    assert widths[0] == 0.0
    assert widths[-1] == 0.0
    assert widths[1] == pytest.approx(1.2 / KERB_TAPER_M)
    assert widths[3] == pytest.approx(1.2)


def test_a_left_frame_starts_on_the_road_edge_and_points_away_from_the_road():
    document = straight_document()
    grid = road(document)
    frame = frame_of(kerb(), track_of(document), grid)
    assert frame is not None
    # The road's left edge (last grid column) on rows 1 to 4, exactly: no crack.
    assert np.array_equal(frame.inner[1:5], grid.positions[1:5, -1])
    # Left of +x travel is -z in the kn5 frame.
    assert frame.out[:, 2] == pytest.approx(-1.0)
    assert frame.s.tolist() == [1.0, 2.0, 4.0, 6.0, 8.0, 9.0]
    assert frame.widths[0] == frame.widths[-1] == 0.0


def test_a_right_frame_starts_on_the_right_road_edge():
    document = straight_document()
    grid = road(document)
    frame = frame_of(kerb(side="right"), track_of(document), grid)
    assert frame is not None
    assert np.array_equal(frame.inner[1:5], grid.positions[1:5, 0])
    assert frame.out[:, 2] == pytest.approx(1.0)


def test_frames_refuse_an_unknown_profile_and_leave_out_empty_stretches():
    document = straight_document()
    track, grid = track_of(document), road(document)
    with pytest.raises(ValueError, match="unknown kerb profile"):
        frame_of(kerb(profile="square"), track, grid)
    plan = kerb_plan([kerb(), kerb(id="k3", sRange=[30.0, 40.0])], track, grid, 0.01)
    assert [f.element for f in plan.frames] == ["k1"]
    assert (plan.kerbs, plan.tolerance_m) == (2, 0.01)


def test_a_frame_on_a_bend_tighter_than_its_width_narrows():
    # Extreme input: 6 m radius, kerb inside the bend starting 5 m left of the centreline
    # and 3 m wide, so its far edge would cross the bend's centre.
    document = circle_document(radius=6.0, count=24)
    frame = frame_of(kerb(widthM=3.0, sRange=[0.0, 30.0]), track_of(document), road(document))
    assert frame is not None
    assert frame.narrowed > 0
    assert frame.widths.max() < 3.0


def test_a_frame_across_the_start_line_runs_on():
    document = circle_document(radius=50.0, count=64)
    track = track_of(document)
    frame = frame_of(kerb(sRange=[track.lap_m - 10.0, 10.0]), track, road(document, plane()))
    assert frame is not None
    assert np.all(np.diff(frame.s) > 0)


def test_group_values_name_the_profile_side_and_tile():
    document = straight_document()
    frame = frame_of(kerb(side="right", profile="ramp"), track_of(document), road(document))
    assert frame is not None
    values = group_values(frame, 2.5)
    assert values == {"Profile": 1.0, "Side": 1.0, "Height": 0.05, "Tile": 2.5}
    names = [item.name for item in KERB_CONTRACT]
    assert set(values) <= set(names)
    assert names[:2] == ["Geometry", "Physics"]
    assert (
        PROFILES.index("rounded")
        == next(i for i in KERB_CONTRACT if i.name == "Profile").default[0]
    )


def test_read_back_kerbs_are_strips_with_faces_up_on_both_sides():
    document = straight_document()
    track, grid = track_of(document), road(document)
    for side in ("left", "right"):
        frame = frame_of(kerb(side=side), track, grid)
        assert frame is not None
        (mesh,) = kerb_meshes(frame, built(frame, plane()))
        assert (mesh.name, mesh.material) == ("polish_kerb_k1_0", KERB_MATERIAL)
        normals = face_normals(mesh)
        big = np.linalg.norm(normals, axis=1) > 1e-9
        out_z = frame.out[0, 2]
        # Top faces point up; skirt faces point away from the road.
        assert np.all((normals[big, 1] > 0) | (normals[big, 2] * out_z > 0))


def test_fit_kerbs_reports_the_gap_misses_and_skipped_kerbs():
    document = straight_document()
    track, grid = track_of(document), road(document)
    surface = plane()
    plan = kerb_plan(
        [kerb(), kerb(id="k2", side="right"), kerb(id="k3", sRange=[30.0, 40.0])], track, grid, 0.01
    )
    reads = [built(frame, surface) for frame in plan.frames[:1]]
    meshes, report = fit_kerbs(plan, reads, surface)
    assert [m.element for m in meshes] == ["k1"]
    assert (report.kerbs, report.skipped, report.misses, report.narrowed) == (1, 2, 0, 0)
    assert report.after_max_m < 1e-9
    # k2 was planned but not built: that fails; k3's empty stretch alone would not.
    assert report.unread == 1
    assert not report.passed
    reads.append(built(plan.frames[1], surface))
    _, report = fit_kerbs(plan, reads, surface)
    assert (report.skipped, report.unread) == (1, 0)
    assert report.passed


def test_a_kerb_off_the_physics_fails_the_fit():
    document = straight_document()
    plan = kerb_plan([kerb()], track_of(document), road(document), 0.01)
    far = plane(extent=(200.0, 300.0))
    _, report = fit_kerbs(plan, [built(plan.frames[0], far)], plane())
    assert report.misses > 0
    assert not report.passed
    assert not KerbReport(1, 0, 0.02, 0, 0, 0, 0.01).passed


def test_top_gap_measures_quad_centres():
    surface = plane()
    points = np.array(
        [
            [[0.0, 1.0, 0.0], [0.0, 1.0, 1.0]],
            [[1.0, 1.0, 0.0], [1.0, 1.2, 1.0]],
        ]
    )
    assert top_gap(points, surface) == pytest.approx(0.05)


def test_long_kerbs_split_into_chunks_that_share_their_seam_rows():
    document = straight_document(count=300)
    plan = kerb_plan([kerb(sRange=[0.0, 590.0])], track_of(document), road(document), 0.01)
    meshes, _ = fit_kerbs(plan, [built(plan.frames[0], plane())], plane())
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


def test_an_empty_plan_fits_nothing():
    meshes, report = fit_kerbs(KerbPlan((), 0, 0.01), [], plane())
    assert meshes == []
    assert report.passed


def test_a_custom_kerb_is_planned_and_built_with_the_flat_preset():
    document = straight_document()
    frame = frame_of(kerb(profile="custom"), track_of(document), road(document))
    assert frame is not None
    assert frame.profile == "custom"
    assert group_values(frame, 1.0)["Profile"] == float(PROFILES.index("flat"))


def test_a_kerb_that_cannot_follow_ribbed_physics_is_left_to_the_editors_kerb():
    # Ribs (2 cm bands) finer than the kerb's stations: the top cannot follow them, so
    # the kerb is not shipped and the editor's ribbed kerb keeps drawing (a warning).
    document = straight_document()
    plan = kerb_plan(
        [kerb(), kerb(id="k2", side="right")], track_of(document), road(document), 0.01
    )
    # why: ribs on the left (-z) only, so the right kerb k2 still fits.
    ribs = lambda x, z: 1.0 + 0.02 * (np.floor(x / 0.15) % 2) * (z < 0)  # noqa: E731
    ribbed = plane(ribs, (-20.0, 40.0), 0.15)
    reads = [built(plan.frames[0], ribbed), built(plan.frames[1], ribbed)]
    meshes, report = fit_kerbs(plan, reads, ribbed)
    assert {m.element for m in meshes} == {"k2"}
    assert [element for element, _ in report.kept] == ["k1"]
    assert report.kept[0][1] > 0.01
    assert report.passed
    (warning,) = report.warnings()
    assert warning.startswith("kerb k1 keeps the editor's kerb: the polished kerb would sit 0.0")
    edges = EdgeBuild([], report, None, ())
    assert edges.warnings() == report.warnings()
    assert EdgeBuild([], None, None, ()).warnings() == []


def test_a_kerb_gap_at_the_tolerance_passes_despite_float_rounding():
    assert KerbReport(1, 0, 0.0100001, 0, 0, 0, 0.01).passed
    assert not KerbReport(1, 0, 0.0102, 0, 0, 0, 0.01).passed
