"""The barrier node groups: shipped barriers built in the .blend and read back (T-120; FR-7)."""

from __future__ import annotations

from dataclasses import replace

import bpy
import numpy as np
import pytest

from stb_plus.blender.barrier_placed import placed_group
from stb_plus.blender.barrier_swept import swept_group
from stb_plus.blender.barriers import add_barriers, read_barrier, read_barriers
from stb_plus.blender.edge_step import edges_step
from stb_plus.blender.edges import missing
from stb_plus.blender.node_math import group_inputs
from stb_plus.build import (
    PLACED_CONTRACT,
    PLACED_OUTPUTS,
    SECTIONS,
    SWEPT_CONTRACT,
    SWEPT_OUTPUTS,
    BarrierFrame,
    BuildPlan,
    EdgeBuild,
    PlacedRead,
    SweptRead,
    contract_differences,
)
from stb_plus.build.barrier_parts import (
    FENCE_GAP_M,
    KINDS,
    TYRE_FACING_GAP_M,
    TYRE_RADIUS_M,
    TYRE_ROW_PITCH_M,
    TYRE_SIDES,
)
from stb_plus.build.barrier_reads import fit_barriers
from stb_plus.build.barriers import FREE_REACH_M, BarrierPlan, BarrierReport, WallFrame
from stb_plus.build.edge_look import default_edge_look, tile_m

STATIONS = 9
"""Stations along each test wall, 1 m apart from s = 2."""
FIRST_S = 2.0
"""Distance along of each test wall's first station."""
FACE_Z = -2.0
"""Where the test walls' faces stand (kn5 z; the road is towards +z on the left)."""
TOP, FOOT = 1.0, -0.3
"""Top and foot of the test walls' physics (kn5 heights)."""


@pytest.fixture(autouse=True)
def _empty() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _frame(side: str = "left", stations: int = STATIONS, reach: float = FREE_REACH_M) -> WallFrame:
    """A straight wall frame along +x; outward is -z on the left, +z on the right."""
    s = FIRST_S + np.arange(stations, dtype=np.float64)
    sign = -1.0 if side == "left" else 1.0
    face = np.stack([s, np.zeros_like(s), np.full_like(s, FACE_Z * -sign)], axis=1)
    out = np.tile([0.0, 0.0, sign], (stations, 1))
    forward = np.tile([1.0, 0.0, 0.0], (stations, 1))
    top, foot = np.full(stations, TOP), np.full(stations, FOOT)
    return WallFrame(s, face, out, forward, top, foot, side, np.full(stations, reach))


def _plan(kind: str, frame: WallFrame | None = None) -> BarrierPlan:
    report = BarrierReport(1, 0, 0, 0.0, (), 0.05)
    return BarrierPlan((BarrierFrame("w1", kind, frame or _frame()),), report)


def _built(kind: str, frame: WallFrame | None = None) -> dict[str, bpy.types.Object]:
    """The part objects of one wall of `kind`, by part."""
    objects = add_barriers(_plan(kind, frame).frames, default_edge_look())
    return {str(obj["stb_part"]): obj for obj in objects}


def _outputs(tree: bpy.types.NodeTree) -> list[tuple[str, str]]:
    return [
        (i.name, i.socket_type)
        for i in tree.interface.items_tree
        if i.item_type == "SOCKET" and i.in_out == "OUTPUT"
    ]


def _evaluated(obj: bpy.types.Object) -> bpy.types.Mesh:
    return obj.evaluated_get(bpy.context.evaluated_depsgraph_get()).data


def test_the_barrier_groups_meet_their_input_contracts() -> None:
    assert contract_differences(group_inputs(swept_group()), SWEPT_CONTRACT) == []
    assert contract_differences(group_inputs(placed_group()), PLACED_CONTRACT) == []
    assert swept_group() is swept_group()
    assert placed_group() is placed_group()


def test_the_barrier_groups_meet_their_output_contracts() -> None:
    parts = _built("armco")
    for tree, outputs, obj in (
        (swept_group(), SWEPT_OUTPUTS, parts["rail"]),
        (placed_group(), PLACED_OUTPUTS, parts["posts"]),
    ):
        assert _outputs(tree) == [("Geometry", "NodeSocketGeometry")]
        attributes = _evaluated(obj).attributes
        for name, kind in list(outputs.items())[1:]:
            assert (attributes[name].data_type, attributes[name].domain) == (kind, "POINT")
        # Nothing of the group's working state is left on the output.
        assert not [a.name for a in attributes if a.name.startswith("stb_tmp_")]
        assert attributes["UVMap"].domain == "CORNER"


@pytest.mark.parametrize(("kind", "part", "section"), [
    ("concrete", "", "concrete"),
    ("armco", "rail", "armco"),
    ("catchFence", "fence", "fence"),
    ("catchFence", "fence_back", "fence_back"),
])  # fmt: skip
def test_each_section_is_swept_between_top_and_foot_and_capped(
    kind: str, part: str, section: str
) -> None:
    obj = _built(kind)[part]
    points = len(SECTIONS[section])
    mesh = _evaluated(obj)
    # The grid, then an n-gon cap at each end (a two-point panel has no area to cap).
    caps = 2 if points > 2 else 0
    assert len(mesh.vertices) == STATIONS * points + caps * points
    assert len(mesh.polygons) == (STATIONS - 1) * (points - 1) + caps
    read = read_barrier(obj)
    assert isinstance(read, SweptRead)
    assert read.points.shape == (STATIONS, points, 3)
    expected = np.maximum(TOP - SECTIONS[section][:, 1], FOOT)
    assert read.points[:, :, 1] == pytest.approx(
        np.broadcast_to(expected, (STATIONS, points)), abs=1e-5
    )
    # Behind the face by the section's outward offsets, never in front of it.
    behind = FACE_Z - read.points[:, :, 2]
    assert behind == pytest.approx(np.broadcast_to(SECTIONS[section][:, 0], behind.shape), abs=1e-5)
    # UVs in repeats: u along by distance, v round the section from its first point.
    tile = tile_m(default_edge_look(), str(obj["stb_material"]))
    assert read.uvs[:, 0, 0] == pytest.approx((FIRST_S + np.arange(STATIONS)) / tile, abs=1e-5)
    assert read.uvs[:, 0, 1] == pytest.approx(0.0, abs=1e-6)
    assert np.all(np.diff(read.uvs[:, :, 1], axis=1) >= -1e-6)


@pytest.mark.parametrize("side", ["left", "right"])
def test_swept_faces_and_caps_point_out_of_the_solid(side: str) -> None:
    obj = _built("concrete", _frame(side))[""]
    mesh = _evaluated(obj)
    # Blender space: kn5 z is -y, so the solid's middle is 0.2 m behind the face.
    sign = -1.0 if side == "left" else 1.0
    inside = np.array([FIRST_S + 4.0, (FACE_Z * -sign + 0.2 * sign) * -1.0, 0.3])
    for polygon in mesh.polygons:
        away = np.array(polygon.center) - inside
        assert float(np.dot(polygon.normal, away)) > 0.0
    caps = [p for p in mesh.polygons if len(p.vertices) == len(SECTIONS["concrete"])]
    assert sorted(round(p.normal.x) for p in caps) == [-1, 1]


def test_a_section_stops_at_the_station_reach() -> None:
    read = read_barrier(_built("concrete", _frame(reach=0.2))[""])
    assert isinstance(read, SweptRead)
    assert (FACE_Z - read.points[:, :, 2]).max() == pytest.approx(0.2, abs=1e-5)


_TYRE_SPACING = 2.0 * TYRE_RADIUS_M + 0.02
_ROW_1 = TYRE_FACING_GAP_M + TYRE_ROW_PITCH_M


@pytest.mark.parametrize(("kind", "part", "spacing", "stand"), [
    ("armco", "posts", 3.0, (0.06, 0.21, 0.5)),
    ("catchFence", "posts", 3.0, (0.01, 0.09, 0.5)),
    ("tyreWall", "tyres_0", _TYRE_SPACING, (TYRE_FACING_GAP_M, TYRE_FACING_GAP_M + 0.6, 0.5)),
    ("tyreWall", "tyres_1", _TYRE_SPACING, (_ROW_1, _ROW_1 + 0.6, 1.0)),
])  # fmt: skip
def test_placed_shapes_stand_at_the_spacing_from_foot_to_top(
    kind: str, part: str, spacing: float, stand: tuple[float, float, float]
) -> None:
    # `stand` is where the shape reaches behind the face (near, far) and its phase.
    reach, phase = stand[:2], stand[2]
    read = read_barrier(_built(kind)[part])
    assert isinstance(read, PlacedRead)
    # The first `phase` spacings in, then every spacing, none past the last station.
    last = FIRST_S + STATIONS - 1
    expected = np.arange(FIRST_S + spacing * phase, last, spacing)
    assert np.unique(read.s.round(4)) == pytest.approx(expected, abs=1e-4)
    assert read.positions[:, 1].min() == pytest.approx(FOOT, abs=1e-5)
    assert read.positions[:, 1].max() == pytest.approx(TOP, abs=1e-5)
    behind = FACE_Z - read.positions[:, 2]
    assert (behind.min(), behind.max()) == pytest.approx(reach, abs=1e-4)
    # Every face points away from its shape's middle (level for sides, up for the top).
    corners = read.positions[read.triangles]
    normals = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    middle = np.stack(
        [
            read.s[read.triangles[:, 0]],
            np.full(len(normals), 0.35),
            np.full(len(normals), FACE_Z - sum(reach) / 2.0),
        ],
        axis=1,
    )
    away = corners.mean(axis=1) - middle
    up = np.abs(normals[:, 1]) > np.abs(normals[:, [0, 2]]).max(axis=1)
    away[:, 1] = np.where(up, 1.0, 0.0)
    assert np.all(np.sum(normals * away, axis=1) > 0)
    assert not np.any(normals[:, 1] < -1e-6)  # no bottoms


def test_a_tyre_stack_has_its_sides_and_a_capped_top() -> None:
    frame = replace(_frame(stations=2), s=np.array([FIRST_S, FIRST_S + 0.5]))
    read = read_barrier(_built("tyreWall", frame)["tyres_0"])
    assert isinstance(read, PlacedRead)
    # One stack: its sides, and the top's n-gon as triangles.
    assert len(read.triangles) == 2 * TYRE_SIDES + TYRE_SIDES - 2
    tile = tile_m(default_edge_look(), "polish_tyres")
    # Side UVs run round the stack (one circumference, on the foot ring) and up its
    # height, in repeats; the top's lie flat in plan, within a radius of the centre.
    foot = read.uvs[np.abs(read.positions[:, 1] - FOOT) < 1e-4]
    assert np.ptp(foot[:, 0]) == pytest.approx(2.0 * np.pi * TYRE_RADIUS_M / tile, abs=1e-4)
    assert read.uvs[:, 1].max() == pytest.approx((TOP - FOOT) / tile, abs=1e-5)
    assert len(foot) == TYRE_SIDES + 1


def test_a_wall_too_short_for_a_shape_builds_none_but_is_built() -> None:
    frame = replace(_frame(stations=2), s=np.array([FIRST_S, FIRST_S + 0.2]))
    read = read_barrier(_built("tyreWall", frame)["tyres_0"])
    assert isinstance(read, PlacedRead)
    assert read.triangles.shape == (0, 3)
    meshes, report = fit_barriers(_plan("tyreWall", frame), [read])
    # Built but empty: only the wall's other parts (its facing, three more rows) are unread.
    assert (meshes, report.unread) == ([], len(KINDS["tyreWall"]) - 1)


def test_the_read_back_parts_ship_and_an_unbuilt_one_fails() -> None:
    plan = _plan("catchFence")
    add_barriers(plan.frames, default_edge_look())
    meshes, report = fit_barriers(plan, read_barriers())
    assert report.passed
    assert {m.name for m in meshes} == {
        "polish_barrier_w1_fence_0", "polish_barrier_w1_fence_back_0", "polish_barrier_w1_posts_0",
    }  # fmt: skip
    back = next(m for m in meshes if m.name == "polish_barrier_w1_fence_back_0")
    assert back.positions[:, 2].max() == pytest.approx(FACE_Z - FENCE_GAP_M, abs=1e-5)
    # The scene check names the part object that is gone, and the report fails.
    edges = EdgeBuild([], None, plan.report, (), default_edge_look(), barrier_plan=plan)
    build = BuildPlan([], [], [], None, None, None, edges=edges)  # type: ignore[arg-type]
    assert missing(build) == []
    bpy.data.objects.remove(bpy.data.objects["stb_barrier_w1_posts"])
    assert missing(build) == ["edge object stb_barrier_w1_posts missing"]
    _, report = fit_barriers(plan, read_barriers())
    assert (report.unread, report.passed) == (1, False)


def test_the_edges_step_builds_reads_back_and_keeps_the_barriers() -> None:
    plan = _plan("armco")
    edges = EdgeBuild([], None, plan.report, (), default_edge_look(), barrier_plan=plan)
    build = BuildPlan([], [], [], None, None, None, edges=edges)  # type: ignore[arg-type]
    values = {"plan": build, "package": type("P", (), {"models": [], "surfaces": []})()}
    objects = edges_step(values)
    assert sorted(o.name for o in objects) == ["stb_barrier_w1_posts", "stb_barrier_w1_rail"]
    kept = values["plan"].edges
    assert kept.barriers.passed
    assert {m.name for m in kept.meshes} == {
        "polish_barrier_w1_rail_0",
        "polish_barrier_w1_posts_0",
    }
    assert edges_step({"plan": replace(build, edges=None)}) == []
