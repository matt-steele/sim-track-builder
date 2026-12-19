"""The racing line's frames in the scene, and the road chunks' track-space UV layer.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from types import SimpleNamespace

import bpy
import numpy as np
import pytest

from stb_plus.blender.bake import add_uv_layer
from stb_plus.blender.track_space import FRAMES_OBJECT, add_frames, missing, read_frames
from stb_plus.build import TRACK_SPACE_UV, LineFrames

COUNT = 6


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _frames() -> LineFrames:
    along = np.arange(COUNT, dtype=np.float64)
    position = np.stack([along, np.ones(COUNT), np.full(COUNT, 2.0)], axis=1)
    forward = np.tile([1.0, 0.0, 0.0], (COUNT, 1))
    up = np.tile([0.0, 1.0, 0.0], (COUNT, 1))
    on_road = np.array([True, True, False, True, True, True])
    return LineFrames(along * 2.0, position, forward, up, on_road, "racing line", True)


def test_frames_round_trip_through_the_scene() -> None:
    frames = _frames()
    add_frames(SimpleNamespace(frames=frames))
    back = read_frames(bpy.data.objects[FRAMES_OBJECT])
    assert back.source == "racing line"
    assert back.closed
    assert np.allclose(back.s, frames.s)
    assert np.allclose(back.position, frames.position)
    assert np.allclose(back.forward, frames.forward)
    assert np.allclose(back.up, frames.up)
    assert np.array_equal(back.on_road, frames.on_road)


def test_no_frames_adds_nothing_and_misses_nothing() -> None:
    plan = SimpleNamespace(frames=None)
    assert add_frames(plan) is None
    assert missing(plan) == []


def test_missing_names_an_absent_or_short_frames_object() -> None:
    plan = SimpleNamespace(frames=_frames())
    assert missing(plan) == [f"{FRAMES_OBJECT} is missing"]
    add_frames(SimpleNamespace(frames=_frames()))
    assert missing(plan) == []
    short = SimpleNamespace(frames=_frames())
    object.__setattr__(short.frames, "s", np.zeros(COUNT + 1))
    assert "points, not" in missing(short)[0]


def test_track_space_layer_holds_the_uvs_per_corner() -> None:
    mesh = bpy.data.meshes.new("quad")
    mesh.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)], [], [(0, 1, 2, 3)])
    obj = bpy.data.objects.new("quad", mesh)
    uvs = np.array([[0.0, -1.0], [4.0, -1.0], [4.0, 1.0], [0.0, 1.0]])
    add_uv_layer(obj, TRACK_SPACE_UV, uvs, np.array([[0, 1, 2, 3]]))
    stored = np.array([d.uv[:] for d in obj.data.uv_layers[TRACK_SPACE_UV].data])
    assert np.allclose(stored, uvs)
