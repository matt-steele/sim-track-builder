"""The kerb node group: shipped kerbs built in the .blend and read back (T-120; FR-5, FR-7)."""

from __future__ import annotations

import bpy
import numpy as np
import pytest

from stb_plus.blender.edge_relief import TILES, relief_tile
from stb_plus.blender.edge_step import hide_tiles
from stb_plus.blender.edges import missing
from stb_plus.blender.kerb_group import kerb_group
from stb_plus.blender.kerbs import add_kerbs, kerb_physics, read_kerb, read_kerbs
from stb_plus.blender.node_math import group_inputs
from stb_plus.build import (
    KERB_CONTRACT,
    BuildPlan,
    EdgeBuild,
    KerbFrame,
    contract_differences,
    load_edge_detail,
    to_blender,
)
from stb_plus.build.edge_look import default_edge_look, tile_m
from stb_plus.build.edge_mesh import EdgeMesh

STATIONS = 9
"""Stations along each test kerb, 1 m apart."""
COLUMNS = 13
"""The contract's default columns across a kerb."""


@pytest.fixture(autouse=True)
def _empty() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _frame(element: str = "k1", side: str = "left", width: float = 1.2) -> KerbFrame:
    """A straight kerb along +x at kn5 height 1, its road edge at z = 0 (left is -z)."""
    s = np.arange(STATIONS, dtype=np.float64)
    inner = np.stack([s, np.ones_like(s), np.zeros_like(s)], axis=1)
    out = np.tile([0.0, 0.0, -1.0 if side == "left" else 1.0], (STATIONS, 1))
    return KerbFrame(element, side, "rounded", 0.05, s, inner, out, np.full(STATIONS, width), 0)


def _ground(name: str, height: float, reach: float) -> bpy.types.Object:
    """A KERB physics quad at kn5 `height`, 3 m right of the road edge to `reach` left (-z)."""
    corners = to_blender(
        np.array(
            [
                [-5.0, height, 3.0],
                [20.0, height, 3.0],
                [20.0, height, -reach],
                [-5.0, height, -reach],
            ]
        )
    )
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(corners.tolist(), [], [(0, 1, 2, 3)])
    obj = bpy.data.objects.new(name, mesh)
    obj["stb_surface"] = "KERB"
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _built(frame: KerbFrame) -> bpy.types.Object:
    (obj,) = add_kerbs((frame,), default_edge_look())
    return obj


def test_the_kerb_group_meets_its_contract() -> None:
    assert contract_differences(group_inputs(kerb_group()), KERB_CONTRACT) == []
    assert kerb_group() is kerb_group()


def test_a_kerb_starts_on_the_road_edge_and_lies_on_the_physics() -> None:
    _ground("1KERB0", 1.0, 3.0)
    frame = _frame()
    read = read_kerb(_built(frame))
    assert read.points.shape == (STATIONS, COLUMNS + 1, 3)
    # The shared column is the road edge as given (single precision), so no crack opens.
    assert np.array_equal(read.points[:, 0], frame.inner.astype(np.float32))
    # The top lies on the physics, the skirt hangs below the outer edge.
    assert read.points[:, 1:-1, 1] == pytest.approx(1.0, abs=1e-5)
    assert read.points[:, -1, 1] == pytest.approx(read.points[:, -2, 1] - 0.05, abs=1e-5)
    assert read.points[:, -2, 2] == pytest.approx(-1.2, abs=1e-5)
    assert (read.missed, read.pulled) == (0, 0)
    # UVs in repeats of the kerb texture: u across, v along.
    tile = tile_m(default_edge_look(), "polish_kerb")
    assert read.uvs[:, -2, 0] == pytest.approx(1.2 / tile, abs=1e-5)
    assert read.uvs[:, 0, 1] == pytest.approx(frame.s / tile, abs=1e-5)


def test_an_outer_edge_past_the_physics_steps_in_or_misses() -> None:
    _ground("1KERB0", 1.0, 1.17)
    read = read_kerb(_built(_frame()))
    # The outer column stepped in 5 mm at a time to the physics' edge; none missed.
    assert (read.missed, read.pulled) == (0, STATIONS)
    assert read.points[:, -2, 2] == pytest.approx(-1.165, abs=2e-3)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _ground("1KERB0", 1.0, 0.8)
    assert read_kerb(_built(_frame())).missed > 0


def test_a_kerb_under_a_bridge_stays_on_the_lower_kerb() -> None:
    _ground("1KERB0", 1.0, 3.0)
    _ground("2KERB1", 6.0, 3.0)
    read = read_kerb(_built(_frame()))
    assert read.points[:, 1:-1, 1] == pytest.approx(1.0, abs=1e-5)


def test_a_right_kerb_turns_its_faces_up() -> None:
    _ground("1KERB0", 1.0, 3.0)
    obj = _built(_frame(side="right", width=0.5))
    evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    normals = [p.normal.z for p in evaluated.data.polygons]
    tops = [z for z in normals if abs(z) > 0.5]
    assert tops
    assert min(tops) > 0.0


def test_kerb_objects_are_found_and_named_in_the_check() -> None:
    _ground("1KERB0", 1.0, 3.0)
    assert kerb_physics().objects.keys() == ["1KERB0"]
    _built(_frame("k7"))
    assert [read.element for read in read_kerbs()] == ["k7"]
    meshes = [
        EdgeMesh(name, element, material, np.zeros((3, 3)), np.zeros((3, 2)), np.array([[0, 1, 2]]))
        for name, element, material in (
            ("polish_kerb_k7_0", "k7", "polish_kerb"),
            ("polish_barrier_w1_0", "w1", "polish_concrete"),
        )
    ]
    edges = EdgeBuild(meshes, None, None, (), default_edge_look())
    plan = BuildPlan([], [], [], None, None, None, edges=edges)  # type: ignore[arg-type]
    # The kerb's meshes come from its kerb object, which exists; the barrier's object does not.
    assert missing(plan) == ["edge object polish_barrier_w1_0 missing"]


def test_relief_tiles_are_hidden_after_the_bake() -> None:
    hide_tiles()  # nothing to hide yet
    relief_tile("polish_kerb", 2.0, 0, load_edge_detail())
    hide_tiles()
    tiles = bpy.data.collections[TILES]
    assert tiles.hide_viewport
    assert tiles.hide_render
