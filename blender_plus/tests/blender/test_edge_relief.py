"""The edges' relief node group and its bake tiles (Matt's bake rule, T-120)."""

from __future__ import annotations

from dataclasses import replace

import bpy
import numpy as np

from stb_plus.bake import image_difference
from stb_plus.blender.bake_normals import bake_high_to_low
from stb_plus.blender.bake_slots import BakeTarget
from stb_plus.blender.bake_stage import HIGH_TAG, MATERIAL_TAG, SIDE_TAG
from stb_plus.blender.edge_relief import (
    TILES,
    add_relief_tiles,
    relief_group,
    relief_tile,
)
from stb_plus.blender.edges import material_for
from stb_plus.blender.node_math import group_inputs
from stb_plus.blender.objects import UV_LAYER
from stb_plus.build import EdgeDetail, contract_differences, load_edge_detail
from stb_plus.build.edge_look import default_edge_look
from stb_plus.core import decode_dds

SIDE = 128
"""Smallest side a relief tile bakes at."""
MEAN_LEVELS = 3.0
"""Mean difference allowed between a flat tile's bake and the pack map, levels of 255."""
MIN_CORRELATION = 0.95
"""Least correlation of a flat tile's bake with the pack map, per channel (red, green)."""
FLAT = {
    "Level": 2,
    "Seams U": 0,
    "Seams V": 0,
    "Seam Width": 0.01,
    "Seam Depth": 0.0,
    "Flutes U": 0,
    "Flute Depth U": 0.0,
    "Flutes V": 0,
    "Flute Depth V": 0.0,
    "Grain Scale": 16.0,
    "Grain Depth": 0.0,
}
"""Relief values that leave a tile flat."""


def _detail(material: str, **values: float) -> EdgeDetail:
    """Edge detail with one material's values: flat, changed by `values`."""
    return EdgeDetail({material: FLAT | values}, 0.04)


def _heights(obj: bpy.types.Object) -> np.ndarray:
    """The evaluated mesh's vertex heights above the object's origin."""
    evaluated = obj.evaluated_get(bpy.context.evaluated_depsgraph_get())
    mesh = evaluated.to_mesh()
    points = np.empty(len(mesh.vertices) * 3)
    mesh.vertices.foreach_get("co", points)
    evaluated.to_mesh_clear()
    return points.reshape(-1, 3)


def test_the_relief_group_meets_its_contract() -> None:
    assert contract_differences(group_inputs(relief_group())) == []
    assert relief_group() is relief_group()


def test_seams_and_flutes_shape_the_high_tile_and_repeat_per_tile() -> None:
    detail = _detail("polish_tyres", Level=6, **{"Seams V": 4, "Seam Depth": 0.01})
    detail.values["polish_tyres"] |= {"Seam Width": 0.04, "Flutes U": 8, "Flute Depth U": 0.002}
    low, high = relief_tile("polish_tyres", 1.0, 0, detail)
    points = _heights(high)
    assert len(points) == (2**6 + 1) ** 2
    assert points[:, 2].min() < -0.009
    assert points[:, 2].max() <= 0.0021
    # Opposite edges of the tile stand at the same heights, so the bake tiles.
    left = points[np.isclose(points[:, 0], 0.0)]
    right = points[np.isclose(points[:, 0], 1.0)]
    left, right = left[np.argsort(left[:, 1])], right[np.argsort(right[:, 1])]
    assert np.allclose(left[:, 2], right[:, 2], atol=1e-6)
    assert low[MATERIAL_TAG] == "polish_tyres"
    assert low.users_collection[0].name == TILES


def test_a_flat_tile_bakes_back_the_pack_normal_map() -> None:
    look = default_edge_look()
    low, high = relief_tile("polish_concrete", 1.5, 1, _detail("polish_concrete"))
    high.data.materials.append(material_for("polish_concrete", look))
    pack = decode_dds(look.pack.textures["concreteNormal"].data)[0][:, :, :3]
    baked = bake_high_to_low([high], BakeTarget([low], UV_LAYER, pack.shape[0]), 0.04).normal
    difference = image_difference(baked, pack, 8)
    # The same picture, softened a little by the bake's sampling; green the same way up.
    assert difference.mean < MEAN_LEVELS, difference
    for channel in (0, 1):
        pair = (baked[:, :, channel].ravel(), pack[:, :, channel].ravel())
        assert np.corrcoef(*pair)[0, 1] > MIN_CORRELATION


def test_relief_tiles_are_tagged_for_every_used_material_with_values() -> None:
    look = default_edge_look()
    detail = load_edge_detail()
    detail = replace(detail, values={k: v | {"Level": 1} for k, v in detail.values.items()})
    lows = add_relief_tiles(look, ["polish_fence", "polish_kerb", "polish_steel"], detail)
    assert [o[MATERIAL_TAG] for o in lows] == ["polish_kerb", "polish_steel"]
    assert all(int(o[SIDE_TAG]) >= SIDE and HIGH_TAG in o for o in lows)
