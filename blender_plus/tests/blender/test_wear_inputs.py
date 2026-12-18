"""The wear's racing line read back from the scene: the curve a person sees is the truth.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

import json
from pathlib import Path

import bpy
import numpy as np
import pytest

from stb_plus.blender.source import add_source
from stb_plus.blender.wear_inputs import racing_object, read_racing_line
from stb_plus.source import source_scene

FIXTURE = Path(__file__).resolve().parents[2] / "contract/fixtures/cholla_ridge"


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _document() -> dict:
    path = FIXTURE / "cholla_ridge.stb-intermediate.json"
    document = json.loads(path.read_text(encoding="utf-8"))
    add_source(source_scene(document, FIXTURE))
    return document["racingLine"]


def test_the_imported_racing_line_reads_back_as_the_document_item() -> None:
    line = _document()
    read = read_racing_line()
    assert read is not None
    assert read["count"] == line["count"]
    assert read["closed"] == line["closed"]
    assert np.allclose(read["positionsM"], np.ravel(line["positionsM"]), atol=1e-3)
    for key in ("speedMs", "lateralG", "longitudinalG"):
        assert np.allclose(read[key], line[key], atol=1e-4)


def test_a_moved_racing_line_moves_the_wear() -> None:
    line = _document()
    racing_object().location.x += 10.0
    read = read_racing_line()
    assert read is not None
    shift = np.reshape(read["positionsM"], (-1, 3)) - np.reshape(line["positionsM"], (-1, 3))
    assert np.allclose(shift, [10.0, 0.0, 0.0], atol=1e-3)


def test_a_scene_without_a_racing_line_reads_none() -> None:
    assert racing_object() is None
    assert read_racing_line() is None
    _document()
    bpy.data.objects.remove(racing_object())
    assert read_racing_line() is None


def test_a_racing_line_without_its_loads_reads_none() -> None:
    _document()
    curve = racing_object().data
    curve.attributes.remove(curve.attributes["lateral_g"])
    assert read_racing_line() is None
