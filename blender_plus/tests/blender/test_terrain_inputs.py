"""The terrain's inputs read back from STB source: the scene is what the terrain builds from.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import bpy
import numpy as np
import pytest

from stb_plus.blender.source import add_source
from stb_plus.blender.terrain_inputs import (
    curve_record,
    heightmap_record,
    point_record,
    read_terrain,
)
from stb_plus.build import scene_terrain_sources, terrain_sources
from stb_plus.source import source_scene
from stb_plus.terrain import TerrainSources

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
POINT = {"id": "p1", "x": 120.0, "z": -40.0, "heightM": 18.0, "radiusM": 150.0}
CURVE = {
    "id": "c1",
    "topWidthM": 12.0,
    "falloffM": 40.0,
    "points": [{"x": 0.0, "z": 200.0, "heightM": 9.0}, {"x": 300.0, "z": 210.0, "heightM": 14.0}],
}


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _imported(document: dict[str, Any], folder: Path) -> None:
    add_source(source_scene(document, folder))


def _reopened(tmp_path: Path) -> None:
    path = tmp_path / "source.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.wm.open_mainfile(filepath=str(path))


def _assert_same(scene: TerrainSources, document: TerrainSources) -> None:
    assert (scene.heights is None) == (document.heights is None)
    if scene.heights is not None and document.heights is not None:
        assert scene.heights.origin_m == document.heights.origin_m
        assert scene.heights.spacing_m == document.heights.spacing_m
        assert np.array_equal(scene.heights.values, document.heights.values)
    assert (scene.shape is None) == (document.shape is None)
    if scene.shape is not None and document.shape is not None:
        assert scene.shape.relief == document.shape.relief
        assert np.array_equal(scene.shape.hills, document.shape.hills)
        assert len(scene.shape.ridges) == len(document.shape.ridges)
        for ours, theirs in zip(scene.shape.ridges, document.shape.ridges, strict=True):
            assert np.array_equal(ours.points, theirs.points)
            assert (ours.top_width_m, ours.falloff_m) == (theirs.top_width_m, theirs.falloff_m)


@pytest.mark.parametrize("path", DOCUMENTS, ids=lambda p: p.parent.name)
def test_the_scenes_terrain_inputs_equal_the_documents(path: Path, tmp_path: Path) -> None:
    document = json.loads(path.read_text(encoding="utf-8"))
    _imported(document, path.parent)
    expected = terrain_sources(document, path.parent)
    _assert_same(scene_terrain_sources(read_terrain()), expected)
    # The saved .blend is the truth too: the same inputs come back from it.
    _reopened(tmp_path)
    _assert_same(scene_terrain_sources(read_terrain()), expected)


def test_moved_added_and_deleted_objects_change_the_inputs(tmp_path: Path) -> None:
    document = json.loads(DOCUMENTS[0].read_text(encoding="utf-8"))
    _imported(document | {"terrain": {"points": [POINT], "curves": [CURVE]}}, tmp_path)
    point, curve = bpy.data.objects["terrain point p1"], bpy.data.objects["terrain curve c1"]
    # why: the single readers want current world matrices, as `read_terrain` makes them.
    bpy.context.view_layer.update()
    assert point_record(point) == POINT
    assert curve_record(curve) == CURVE
    assert heightmap_record() is None
    # A person lifts the hill, widens it, drags the ridge east and copies the hill.
    point.location.z += 6.0
    point.scale = (200.0, 200.0, 200.0)
    curve.location.x = 50.0
    copy = point.copy()
    point.users_collection[0].objects.link(copy)
    copy.location.x = -300.0
    scene = read_terrain()
    lifted, copied = scene.points
    assert (lifted["id"], lifted["heightM"], lifted["radiusM"]) == ("p1", 24.0, 200.0)
    assert (copied["x"], copied["z"]) == (-300.0, POINT["z"])
    assert [p["x"] for p in scene.curves[0]["points"]] == [50.0, 350.0]
    assert scene.curves[0]["falloffM"] == CURVE["falloffM"]
    # Deleting them leaves nothing to shape the land.
    bpy.data.batch_remove([point, copy, curve])
    assert scene_terrain_sources(read_terrain()) == TerrainSources()


def test_an_empty_file_has_no_terrain_inputs() -> None:
    scene = read_terrain()
    assert (scene.setting, list(scene.points), list(scene.curves), scene.heightmap) == (
        None,
        [],
        [],
        None,
    )
