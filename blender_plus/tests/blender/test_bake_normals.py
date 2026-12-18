"""High-resolution geometry baked to a normal map on its low mesh (FR-33)."""

from __future__ import annotations

import bpy
import numpy as np
import pytest

from stb_plus.bake import image_difference
from stb_plus.blender.bake_normals import BAKE_NODE, bake_high_to_low
from stb_plus.blender.bake_slots import BakeTarget

SIDE = 64
SLOPE = 0.5
"""Rise per metre of the high mesh's ramp, along +x on its right half."""


def _low() -> bpy.types.Object:
    """A flat 2 m square, two triangles, UVs filling the image (u along x, v along y)."""
    mesh = bpy.data.meshes.new("stb_test_low")
    mesh.from_pydata([(0, 0, 0), (2, 0, 0), (2, 2, 0), (0, 2, 0)], [], [(0, 1, 2), (0, 2, 3)])
    uvs = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    mesh.uv_layers.new(name="atlas").data.foreach_set("uv", np.asarray(uvs, "f4").ravel())
    obj = bpy.data.objects.new("stb_test_low", mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _high() -> bpy.types.Object:
    """The same square in strips: flat on the left half, a ramp rising along +x on the right."""
    xs = np.linspace(0.0, 2.0, 41)
    points = [(x, y, max(0.0, x - 1.0) * SLOPE) for x in xs for y in (0.0, 2.0)]
    faces = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(len(xs) - 1)]
    mesh = bpy.data.meshes.new("stb_test_high")
    mesh.from_pydata(points, [], faces)
    obj = bpy.data.objects.new("stb_test_high", mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def test_a_ramp_on_the_high_mesh_tilts_the_low_meshs_normal_map() -> None:
    low, high = _low(), _high()
    baked = bake_high_to_low([high], BakeTarget([low], "atlas", SIDE), 1.0)
    # Flat on the left; on the right the normal leans back along -u by the ramp's slope.
    lean = SLOPE / np.hypot(SLOPE, 1.0)
    expected = np.empty((SIDE, SIDE, 3), dtype=np.uint8)
    expected[:, : SIDE // 2] = (128, 128, 255)
    expected[:, SIDE // 2 :] = np.rint(
        127.5 + 127.5 * np.array((-lean, 0.0, 1.0 / np.hypot(SLOPE, 1.0)))
    )
    difference = image_difference(baked.normal, expected, 4)
    assert difference.bad_share < 0.05, difference
    assert baked.coverage == pytest.approx(0.5, abs=0.05)
    assert bpy.data.images["stb_bake_stb_test_low_nm"].packed_file is not None
    # A bare low mesh is handed back bare: the material lent for the bake is gone.
    assert len(low.material_slots) == 0
    assert "stb_test_low_bake" not in bpy.data.materials
    # Twice the same, and a side that is no power of two bakes at the next one down.
    again = bake_high_to_low([high], BakeTarget([low], "atlas", SIDE + 5), 1.0)
    assert np.array_equal(baked.normal, again.normal)
    assert again.coverage == baked.coverage


def test_a_low_mesh_keeps_its_own_material_and_the_scene_its_settings() -> None:
    low, high = _low(), _high()
    material = bpy.data.materials.new("stb_test_low_own")
    material.use_nodes = True
    low.data.materials.append(material)
    scene = bpy.context.scene
    scene.render.engine = "BLENDER_EEVEE"
    bake_high_to_low([high], BakeTarget([low], "atlas", SIDE), 1.0)
    assert low.active_material == material
    assert BAKE_NODE not in material.node_tree.nodes
    assert scene.render.engine == "BLENDER_EEVEE"


def test_detail_beyond_the_reach_is_left_flat_and_bad_calls_are_refused() -> None:
    low, high = _low(), _high()
    high.location.z = 5.0
    baked = bake_high_to_low([high], BakeTarget([low], "atlas", SIDE), 0.5)
    assert baked.coverage == 0.0
    with pytest.raises(ValueError, match="exactly one low mesh"):
        bake_high_to_low([], BakeTarget([low], "atlas", SIDE), 0.5)
