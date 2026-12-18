"""Tagged low objects baked from their high objects in the build's bake step (FR-33)."""

from __future__ import annotations

import bpy
import numpy as np

from stb_plus.blender.bake_stage import HIGH_MISSING, HIGH_TAG, MATERIAL_TAKEN, bake_tagged, tag_low
from stb_plus.blender.objects import UV_LAYER

SIDE = 32


def _low(name: str, material: str) -> bpy.types.Object:
    """A flat 2 m square with UVs filling the image, drawn with kn5 material `material`."""
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([(0, 0, 0), (2, 0, 0), (2, 2, 0), (0, 2, 0)], [], [(0, 1, 2), (0, 2, 3)])
    uvs = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    mesh.uv_layers.new(name=UV_LAYER).data.foreach_set("uv", np.asarray(uvs, "f4").ravel())
    obj = bpy.data.objects.new(name, mesh)
    obj["stb_material"] = material
    bpy.context.scene.collection.objects.link(obj)
    return obj


def _ramp(name: str) -> bpy.types.Object:
    """The same square as one ramp rising along +x."""
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([(0, 0, 0), (2, 0, 1), (2, 2, 1), (0, 2, 0)], [], [(0, 1, 2, 3)])
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    return obj


def test_tagged_low_objects_get_their_maps_by_kn5_material() -> None:
    for old in [o for o in bpy.data.objects if HIGH_TAG in o]:
        del old[HIGH_TAG]
    high = _ramp("stb_test_ramp")
    wall = _low("stb_test_wall", "wall")
    twin = _low("stb_test_wall_twin", "wall")
    orphan = _low("stb_test_orphan", "post")
    for low in (wall, twin, orphan):
        tag_low(low, [high], 1.5, SIDE)
    orphan[HIGH_TAG] = '["stb_test_gone"]'
    maps, report = bake_tagged()
    assert list(maps) == ["wall"]
    # The ramp leans the whole map back along -u.
    assert maps["wall"].shape == (SIDE, SIDE, 3)
    assert maps["wall"][:, :, 0].mean() < 100
    by_object = {entry["object"]: entry for entry in report}
    assert by_object["stb_test_wall"]["side"] == SIDE
    assert by_object["stb_test_wall"]["coverage"] > 0.9
    assert by_object["stb_test_wall_twin"]["problem"] == MATERIAL_TAKEN
    assert by_object["stb_test_orphan"]["problem"] == HIGH_MISSING
    # FR-16: the preset's cap shrinks a map whose tag asks for more.
    capped, report = bake_tagged(SIDE // 2)
    assert capped["wall"].shape == (SIDE // 2, SIDE // 2, 3)
    assert {entry["object"]: entry for entry in report}["stb_test_wall"]["side"] == SIDE // 2
