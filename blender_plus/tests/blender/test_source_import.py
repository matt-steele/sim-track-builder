"""The import step in Blender: every document input in STB source, kept through a save.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import bpy
import numpy as np
import pytest

from stb_plus.blender.source import SOURCE, add_source
from stb_plus.source import source_scene

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _reopened(tmp_path: Path) -> None:
    path = tmp_path / "source.blend"
    bpy.ops.wm.save_as_mainfile(filepath=str(path))
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.wm.open_mainfile(filepath=str(path))


def _objects(kind: str) -> list[Any]:
    return [o for o in bpy.data.objects if o.get("stb_kind") == kind]


@pytest.mark.parametrize("path", DOCUMENTS, ids=lambda p: p.parent.name)
def test_every_input_survives_a_save_with_its_ids(path: Path, tmp_path: Path) -> None:
    document = json.loads(path.read_text(encoding="utf-8"))
    scene = source_scene(document, path.parent)
    add_source(scene)
    _reopened(tmp_path)
    source = bpy.data.collections[SOURCE]
    assert source.hide_render
    assert not source.hide_viewport
    assert len(source.all_objects) == len(scene.curves) + len(scene.markers)
    assert {o["stb_id"] for o in _objects("kerb")} == {k["id"] for k in document["kerbs"]}
    assert len(_objects("pit box")) == len(document["pitLane"]["boxes"])
    racing = bpy.data.objects["racing line"].data
    speed = np.empty(len(racing.points), dtype=np.float32)
    racing.attributes["speed_ms"].data.foreach_get("value", speed)
    assert np.allclose(speed, document["racingLine"]["speedMs"], atol=1e-4)
    assert racing.attributes["cyclic"].data[0].value == document["racingLine"]["closed"]
    assert json.loads(bpy.context.scene["stb_sky"]) == document["sky"]
    assert json.loads(bpy.context.scene["stb_terrain"])["relief"] == document["terrain"]["relief"]
    assert "sky" in list(bpy.context.scene["stb_unused_fields"])
    record = json.loads(bpy.data.objects["area a1"]["stb_record"])
    assert record["surface"] == document["areas"][0]["surface"]


def test_the_heightmap_is_a_packed_float_image(tmp_path: Path) -> None:
    path = FIXTURES / "cholla_ridge/cholla_ridge.stb-intermediate.json"
    scene = source_scene(json.loads(path.read_text(encoding="utf-8")), path.parent)
    add_source(scene)
    _reopened(tmp_path)
    image = bpy.data.images["heightmap"]
    values = scene.images[0].values
    assert values is not None
    assert tuple(image.size) == (values.shape[1], values.shape[0])
    assert image.packed_file is not None
    pixels = np.empty(len(image.pixels), dtype=np.float32)
    image.pixels.foreach_get(pixels)
    assert np.allclose(pixels[0::4], values.ravel())


def test_structures_and_photos_and_a_rerun(tmp_path: Path) -> None:
    (tmp_path / "a.png").write_bytes(_png())
    path = DOCUMENTS[0]
    document = json.loads(path.read_text(encoding="utf-8")) | {
        "aerialPhoto": {"file": "a.png"},
        "structures": [
            {
                "id": "g",
                "kind": "grandstand",
                "position": [0.0, 0.0, 0.0],
                "rotationDeg": 0.0,
                "widthM": 20.0,
                "depthM": 8.0,
                "heightM": 6.0,
                "meshes": ["GS"],
            }
        ],
        "centreline": {"samples": document_samples(path)[:1]},
        "kerbs": [{"id": "k", "side": "left", "sRange": [1e9, 1e9 + 1]}],
    }
    scene = source_scene(document, tmp_path)
    add_source(scene)
    add_source(scene)
    (box,) = _objects("structure")
    assert box.empty_display_type == "CUBE"
    assert tuple(round(v, 3) for v in box.scale) == (10.0, 4.0, 3.0)
    assert bpy.data.images["aerial photo"].packed_file is None
    assert len(_objects("kerb")) == 1
    assert len(bpy.data.objects["kerb k"].data.points) == 0


def document_samples(path: Path) -> list[Any]:
    return list(json.loads(path.read_text(encoding="utf-8"))["centreline"]["samples"])


def _png() -> bytes:
    image = bpy.data.images.new("tmp", 2, 2)
    image.filepath_raw = str(Path(bpy.app.tempdir or "/tmp") / "tmp_source.png")
    image.file_format = "PNG"
    image.save()
    data = Path(image.filepath_raw).read_bytes()
    bpy.data.images.remove(image)
    return data
