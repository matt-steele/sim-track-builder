"""The terrain's inputs as the scene holds them, back as terrain sources (T-116)."""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import numpy as np
import pytest

from stb_plus.build import from_blender, scene_terrain_sources, terrain_sources
from stb_plus.source import source_scene
from stb_plus.terrain import (
    FieldError,
    SceneTerrain,
    TerrainSources,
    moved_curve,
    moved_point,
    scene_heights,
    scene_sources,
    terrain_shape,
)
from test_terrain_shape import TERRAIN

FIXTURES = Path(__file__).resolve().parents[1] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
POINT = TERRAIN["points"][0]
CURVE = TERRAIN["curves"][0]


def _as_blender_stores(points: np.ndarray) -> np.ndarray:
    """kn5 points of Blender positions after their trip through 32-bit floats."""
    return from_blender(np.asarray(points, dtype=np.float32).astype(np.float64))


def _scene_of(document: dict[str, Any], folder: Path) -> SceneTerrain:
    """The records a Blender scene would hand back for `document`, untouched."""
    scene = source_scene(document, folder)
    points = [
        moved_point(m.record, _as_blender_stores(m.location), float(np.float32(m.size[0])))
        for m in scene.markers
        if m.kind == "terrain point" and m.size is not None
    ]
    curves = [
        moved_curve(c.record, _as_blender_stores(c.points))
        for c in scene.curves
        if c.kind == "terrain curve"
    ]
    heights = [(dict(i.record), i.values) for i in scene.images if i.values is not None]
    return SceneTerrain(scene.settings.get("terrain"), points, curves, (heights or [None])[0])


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
def test_an_untouched_scene_gives_the_documents_sources_to_the_bit(path: Path) -> None:
    document = json.loads(path.read_text(encoding="utf-8"))
    scene = scene_terrain_sources(_scene_of(document, path.parent))
    _assert_same(scene, terrain_sources(document, path.parent))


def test_a_point_keeps_its_item_until_the_object_moves() -> None:
    at = np.array([POINT["x"], POINT["heightM"], POINT["z"]])
    assert moved_point(POINT, at + 0.004, POINT["radiusM"]) == POINT
    lifted = moved_point(POINT, at + np.array([0.0, 5.0, 0.0]), POINT["radiusM"])
    assert lifted == POINT | {"heightM": 35.0}
    assert moved_point(POINT, at, 150.0)["radiusM"] == 150.0
    # A sphere a person added by hand has no item: it is one from where it stands.
    assert moved_point({}, at, 80.0) == {"x": 100.0, "heightM": 30.0, "z": -50.0, "radiusM": 80.0}


def test_a_curve_keeps_its_item_until_a_point_moves_or_is_added() -> None:
    points = np.array([[p["x"], p["heightM"], p["z"]] for p in CURVE["points"]])
    assert moved_curve(CURVE, points + 0.004) == CURVE
    assert moved_curve(CURVE, np.zeros((0, 3))) == CURVE
    moved = moved_curve(CURVE, points + np.array([0.0, 0.0, 25.0]))
    assert [p["z"] for p in moved["points"]] == [325.0, 325.0]
    assert (moved["id"], moved["topWidthM"]) == (CURVE["id"], CURVE["topWidthM"])
    longer = moved_curve(CURVE, np.vstack([points, [[800.0, 5.0, 300.0]]]))
    assert len(longer["points"]) == 3


def test_scene_heights_read_a_usable_grid() -> None:
    record = {"originM": [-10.0, 20.0], "spacingM": 10.0}
    field = scene_heights(record, np.arange(6.0).reshape(2, 3))
    assert (field.origin_m, field.spacing_m, field.values.shape) == ((-10.0, 20.0), 10.0, (2, 3))


GOOD_RECORD = {"originM": [-10.0, 20.0], "spacingM": 10.0}


@pytest.mark.parametrize(
    ("record", "values", "message"),
    [
        ({}, np.zeros((2, 2)), "incomplete"),
        (GOOD_RECORD | {"spacingM": 0.0}, np.zeros((2, 2)), "above zero"),
        (GOOD_RECORD, np.zeros((0, 2)), "out of range"),
        (GOOD_RECORD, np.full((2, 2), np.nan), "not finite"),
    ],
)
def test_scene_heights_refuse_what_export_refuses(record, values, message) -> None:
    with pytest.raises(FieldError, match=message):
        scene_heights(record, values)


def test_scene_sources_follow_the_scenes_objects() -> None:
    assert scene_sources(SceneTerrain()) == TerrainSources()
    setting = {"relief": TERRAIN["relief"]}
    whole = scene_sources(SceneTerrain(setting, TERRAIN["points"], TERRAIN["curves"]))
    with pytest.raises(FieldError):
        scene_sources(SceneTerrain(heightmap=({}, np.zeros((2, 2)))))
    _assert_same(whole, TerrainSources(shape=terrain_shape(TERRAIN)))
    # A deleted point is gone from the land; an added one is in it.
    fewer = scene_sources(SceneTerrain(setting, [], TERRAIN["curves"]))
    assert fewer.shape is not None
    assert len(fewer.shape.hills) == 0
    extra = moved_point({}, np.array([0.0, 12.0, 0.0]), 90.0)
    more = scene_sources(SceneTerrain(setting, [*TERRAIN["points"], extra], []))
    assert more.shape is not None
    assert len(more.shape.hills) == 2


def test_the_order_of_points_and_curves_does_not_change_the_shape() -> None:
    second = POINT | {"id": "t2", "x": -40.0}
    other = CURVE | {"id": "c2", "topWidthM": 5.0}
    one = terrain_shape({"points": [POINT, second], "curves": [CURVE, other]})
    two = terrain_shape({"points": [second, POINT], "curves": [other, CURVE]})
    assert one is not None
    assert two is not None
    assert np.array_equal(one.hills, two.hills)
    assert [r.top_width_m for r in one.ridges] == [r.top_width_m for r in two.ridges]
