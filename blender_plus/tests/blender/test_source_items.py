"""The import step's item builders in Blender, called directly: markers and images.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

import json
from pathlib import Path

import bpy
import numpy as np
import pytest
from mathutils import Vector

from stb_plus.blender.source import add_image, add_marker
from stb_plus.source import SourceImage, SourceMarker


@pytest.fixture(autouse=True)
def _empty_scene() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)


def _target() -> bpy.types.Collection:
    target = bpy.data.collections.new("target")
    bpy.context.scene.collection.children.link(target)
    return target


def test_a_marker_faces_forward_with_up_kept_and_its_record() -> None:
    target = _target()
    item = SourceMarker(
        "pit box 3",
        "pit box",
        np.array([1.0, 2.0, 3.0]),
        np.array([1.0, 0.0, 0.0]),
        record={"id": 3, "s": 12.0},
    )
    obj = add_marker(item, target)
    assert obj.name in target.objects
    assert obj.empty_display_type == "SINGLE_ARROW"
    assert tuple(obj.location) == pytest.approx((1.0, 2.0, 3.0))
    # The arrow (local Y) points along forward; local Z stays world up.
    matrix = obj.rotation_euler.to_matrix()
    assert tuple(matrix @ Vector((0, 1, 0))) == pytest.approx((1.0, 0.0, 0.0), abs=1e-6)
    assert tuple(matrix @ Vector((0, 0, 1))) == pytest.approx((0.0, 0.0, 1.0), abs=1e-6)
    assert (obj["stb_kind"], obj["stb_id"]) == ("pit box", "3")
    assert json.loads(obj["stb_record"]) == {"id": 3, "s": 12.0}


def test_a_structure_is_a_half_size_box_and_a_terrain_point_a_full_radius_sphere() -> None:
    target = _target()
    box = add_marker(SourceMarker("structure g", "structure", np.zeros(3), size=(20, 8, 6)), target)
    point = add_marker(
        SourceMarker("terrain point p", "terrain point", np.zeros(3), size=(5, 5, 5)), target
    )
    assert box.empty_display_type == "CUBE"
    assert tuple(box.scale) == pytest.approx((10.0, 4.0, 3.0))
    assert point.empty_display_type == "SPHERE"
    assert tuple(point.scale) == pytest.approx((5.0, 5.0, 5.0))
    assert "stb_id" not in box
    assert tuple(box.rotation_euler) == pytest.approx((0.0, 0.0, 0.0))


def test_values_become_a_packed_float_image_kept_without_users() -> None:
    values = np.arange(6, dtype=np.float32).reshape(2, 3)
    image = add_image(SourceImage("heightmap", "heightmap", values, None, {"file": "h.bin"}))
    assert tuple(image.size) == (3, 2)
    assert image.is_float
    assert image.packed_file is not None
    assert image.use_fake_user
    pixels = np.empty(len(image.pixels), dtype=np.float32)
    image.pixels.foreach_get(pixels)
    assert np.allclose(pixels.reshape(-1, 4)[:, 0], values.ravel())
    assert np.allclose(pixels.reshape(-1, 4)[:, 3], 1.0)
    assert image["stb_kind"] == "heightmap"


def test_a_found_aerial_photo_loads_by_reference(tmp_path: Path) -> None:
    path = tmp_path / "photo.png"
    _write_png(path, 4, 2)
    image = add_image(SourceImage("aerial photo", "aerial photo", None, path, {"file": path.name}))
    assert image.name == "aerial photo"
    assert Path(bpy.path.abspath(image.filepath)) == path
    assert tuple(image.size) == (4, 2)
    assert image.has_data
    assert image.packed_file is None
    assert image.use_fake_user
    assert json.loads(image["stb_record"]) == {"file": "photo.png"}


def _write_png(path: Path, width: int, height: int) -> None:
    image = bpy.data.images.new("tmp", width, height)
    image.filepath_raw = str(path)
    image.file_format = "PNG"
    image.save()
    bpy.data.images.remove(image)
