"""The scatter pack's rock detail bake keeps the build's normal-map convention (FR-33).

The rock's OBJ is written with v flipped (`low_shape`), so the bake's rows are flipped
and its green turned round: in the kn5's UVs, green leans towards +v exactly as a map
from `bake_stage.bake_tagged` (whose UVs are not flipped) does for the same surface.
"""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.bake_normals import bake_high_to_low
from stb_plus.blender.bake_slots import BakeTarget
from stb_plus.blender.scatter_assets import bake_detail, low_shape

SIDE = 32
TEETH = 20
RISE = 0.05


def _low() -> bpy.types.Object:
    """A flat 2 m square, its UVs filling the image."""
    mesh = bpy.data.meshes.new("stb_test_rock_low")
    mesh.from_pydata([(0, 0, 0), (2, 0, 0), (2, 2, 0), (0, 2, 0)], [], [(0, 1, 2), (0, 2, 3)])
    corners = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    mesh.uv_layers.new(name="UVMap").data.foreach_set("uv", np.asarray(corners, "f4").ravel())
    obj = bpy.data.objects.new("stb_test_rock_low", mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _teeth() -> bpy.types.Object:
    """Teeth over the square, each rising along +y (slope 0.5) within the bake's reach."""
    points, faces = [], []
    for tooth in range(TEETH):
        y0, y1 = 2 * tooth / TEETH, 2 * (tooth + 1) / TEETH
        start = len(points)
        points += [(0, y0, -RISE / 2), (2, y0, -RISE / 2), (2, y1, RISE / 2), (0, y1, RISE / 2)]
        faces.append((start, start + 1, start + 2, start + 3))
    mesh = bpy.data.meshes.new("stb_test_rock_high")
    mesh.from_pydata(points, [], faces)
    obj = bpy.data.objects.new("stb_test_rock_high", mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def test_the_rock_detail_leans_the_same_way_as_the_builds_maps() -> None:
    low, high = _low(), _teeth()
    detail = bake_detail(high, low, SIDE)
    # The build's own bake of the same surface, with unflipped UVs (v as in Blender).
    target = BakeTarget([low], "UVMap", SIDE)
    build = bake_high_to_low([high], target, max(low.dimensions) * 0.03).normal
    # The teeth face -y: -v in Blender's UVs, so +v in the OBJ's flipped ones.
    assert build[:, :, 1].mean() < 100
    assert detail[:, :, 1].mean() > 155
    assert abs(float(detail[:, :, 0].mean()) - 128) < 6
    # Rows are flipped with v; the OBJ's UVs say so.
    assert np.allclose(low_shape(low).uvs[:, 1], 1.0 - np.array([0, 0, 1, 0, 1, 1]))
    assert detail.flags.c_contiguous
