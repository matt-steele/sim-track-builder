"""The terrain material's graph baked to the multilayer shader's slots (FR-33)."""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import Any

import bpy
import numpy as np
import pytest

from stb_plus.blender.bake_scene import as_one
from stb_plus.blender.bake_slots import kept_slots
from stb_plus.blender.bake_stage import bake_terrain_part
from stb_plus.blender.bake_terrain import (
    RELIEF_SHADE,
    TERRAIN_SCOPE,
    add_terrain_slots,
    bake_terrain,
)
from stb_plus.blender.objects import UV_LAYER
from stb_plus.blender.terrain import RELIEF_NORMAL
from stb_plus.core import Material, Texture, decode_dds, encode_dds
from stb_plus.terrain import TERRAIN_SHADER
from stb_plus.terrain.material import MACRO_NAME, MASK_NAME

SIDE = 32
SAMPLERS = {"txDiffuse": MACRO_NAME, "txMask": MASK_NAME}
SLOPE_RED = 90
"""Stored red of the sloped half of the relief map (128 is flat)."""


def _image(name: str, rgba: np.ndarray, space: str) -> bpy.types.Image:
    image = bpy.data.images.new(name, rgba.shape[1], rgba.shape[0], alpha=True)
    image.colorspace_settings.name = space
    image.pixels.foreach_set((rgba.astype(np.float32) / 255.0).ravel())
    return image


def _mask() -> np.ndarray:
    """Layer weights with a pattern in every channel, and no fourth weight on one half."""
    rows, columns = np.mgrid[0:SIDE, 0:SIDE]
    alpha = np.where(columns < SIDE // 2, 0, 200)
    return np.dstack([rows * 7, columns * 7, 255 - rows * 7, alpha]).astype(np.uint8)


def _macro() -> np.ndarray:
    rows, columns = np.mgrid[0:SIDE, 0:SIDE]
    opaque = np.full_like(rows, 255)
    return np.dstack([120 + rows, 100 + columns, 90 + rows, opaque]).astype(np.uint8)


def _relief() -> np.ndarray:
    """Flat on the left half; on the right the normal leans along -u."""
    rgba = np.full((SIDE, SIDE, 4), (128, 128, 255, 255), dtype=np.uint8)
    rgba[:, SIDE // 2 :, 0] = SLOPE_RED
    return rgba


def _terrain(name: str, relief: bool) -> bpy.types.Object:
    """A 1 m square whose UVs fill the frame, with the terrain's image nodes."""
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)], [], [(0, 1, 2), (0, 2, 3)])
    uvs = [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)]
    mesh.uv_layers.new(name=UV_LAYER).data.foreach_set("uv", np.asarray(uvs, "f4").ravel())
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(obj)
    for old in [i for i in bpy.data.images if i.name.startswith("stb_terrain_")]:
        bpy.data.images.remove(old)
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes = material.node_tree.nodes
    pictures = [
        (f"stb_terrain_{MASK_NAME}", _mask(), "Non-Color", ""),
        (f"stb_terrain_{MACRO_NAME}", _macro(), "sRGB", ""),
    ]
    if relief:
        pictures.append(("stb_terrain_relief_nm", _relief(), "Non-Color", RELIEF_NORMAL))
    for image_name, rgba, space, label in pictures:
        node = nodes.new("ShaderNodeTexImage")
        node.image = _image(image_name, rgba, space)
        node.interpolation = "Closest"
        node.label = label
    mesh.materials.append(material)
    return obj


def test_the_mask_and_macro_bake_back_as_they_were_painted() -> None:
    obj = _terrain("stb_test_terrain", relief=False)
    baked = bake_terrain([obj], SAMPLERS, SIDE)
    # Every weight survives, the first three also where the fourth is zero.
    assert np.abs(baked["txMask"].astype(int) - _mask()).max() <= 1
    assert np.abs(baked["txDiffuse"].astype(int) - _macro()[:, :, :3]).max() <= 1
    # The images keep apart from the road's, and stay in the .blend.
    assert bpy.data.images["stb_bake_terrain_txMask"].packed_file is not None
    kept = kept_slots(TERRAIN_SHADER, TERRAIN_SCOPE)
    assert np.array_equal(kept["txMask"], baked["txMask"])


def test_lost_relief_shades_the_macro_where_it_is_steep() -> None:
    obj = _terrain("stb_test_relief", relief=True)
    baked = bake_terrain([obj], SAMPLERS, SIDE)["txDiffuse"].astype(float)
    macro = _macro()[:, :, :3].astype(float)
    left, right = slice(0, SIDE // 2), slice(SIDE // 2, SIDE)
    assert np.abs(baked[:, left] - macro[:, left]).max() <= 1
    # The tone multiplies the linear colour: 1 - RELIEF_SHADE * the slope's sine.
    tone = 1.0 - RELIEF_SHADE * 2.0 * (128 - SLOPE_RED) / 255.0
    linear = (macro[:, right] / 255.0) ** 2.2
    expected = 255.0 * (linear * tone) ** (1 / 2.2)
    assert np.abs(baked[:, right] - expected).max() <= 4
    assert baked[:, right].mean() < macro[:, right].mean() - 10


def test_a_material_without_the_terrains_images_is_refused() -> None:
    material = bpy.data.materials.new("stb_test_bare")
    material.use_nodes = True
    with pytest.raises(ValueError, match="no image stb_terrain_"):
        add_terrain_slots(material, {"txDiffuse": "absent.dds", "txMask": "absent.dds"})


@dataclass(frozen=True)
class _Paint:
    material: Material
    textures: list[Texture]
    relief: Any = None


@dataclass(frozen=True)
class _Part:
    paint: _Paint
    paint_px: int = SIDE
    relief_px: int = SIDE // 2


@dataclass(frozen=True)
class _Preset:
    bake_px: int | None


@dataclass(frozen=True)
class _Plan:
    terrain: _Part | None
    preset: _Preset | None = None


def test_the_bake_step_puts_the_baked_slots_in_the_plans_paint() -> None:
    obj = _terrain("stb_test_part", relief=True)
    white = np.full((SIDE, SIDE, 4), 255, dtype=np.uint8)
    textures = [
        Texture(1, MASK_NAME, encode_dds(white, "BC3")),
        Texture(1, MACRO_NAME, encode_dds(white, "BC1")),
        Texture(1, "layer.dds", b"layer"),
    ]
    material = Material("terrain", TERRAIN_SHADER, 0, False, 0, {}, SAMPLERS)
    plan = _Plan(_Part(_Paint(material, textures, relief=("grid", "points"))))
    values: dict[str, Any] = {"plan": plan, "terrain": [obj], "bake": {}}
    bake_terrain_part(values)
    after = values["plan"].terrain.paint.textures
    assert after[2] is textures[2]
    macro = decode_dds(after[1].data)[0][:, :, :3].astype(int)
    assert np.abs(macro[:, : SIDE // 2 - 2] - _macro()[:, : SIDE // 2 - 2, :3]).mean() < 6
    assert values["bake"]["terrain"] == {
        "shader": TERRAIN_SHADER,
        "side": SIDE,
        "sceneSide": SIDE,
        "reliefPx": SIDE // 2,
        "relief": "shade in txDiffuse",
    }
    # Without terrain (none planned, or its step left out) nothing is baked.
    for idle in ({"plan": _Plan(None), "terrain": [obj]}, {"plan": plan}):
        untouched: dict[str, Any] = {**idle, "bake": {}}
        bake_terrain_part(untouched)
        assert untouched["bake"] == {}
    flat = replace(
        plan, terrain=replace(plan.terrain, paint=replace(plan.terrain.paint, relief=None))
    )
    unshaded: dict[str, Any] = {
        "plan": flat,
        "terrain": [_terrain("stb_test_flat", False)],
        "bake": {},
    }
    bake_terrain_part(unshaded)
    assert unshaded["bake"]["terrain"]["relief"] == "none"
    assert unshaded["bake"]["terrain"]["reliefPx"] is None
    # FR-16: a cheaper preset's cap writes the same scene's bake smaller; the scene keeps it.
    capped: dict[str, Any] = {**unshaded, "plan": replace(flat, preset=_Preset(SIDE // 4))}
    bake_terrain_part(capped)
    assert capped["bake"]["terrain"]["side"] == SIDE // 4
    assert capped["bake"]["terrain"]["sceneSide"] == SIDE
    mask = decode_dds(capped["plan"].terrain.paint.textures[0].data)[0]
    assert mask.shape[0] == SIDE // 4


def test_a_failed_join_leaves_no_copies_behind() -> None:
    first = _terrain("stb_test_join_a", relief=False)
    empty = bpy.data.objects.new("stb_test_empty", None)
    before = (len(bpy.data.objects), len(bpy.data.meshes))
    with pytest.raises(AttributeError), as_one([first, empty]):
        pass
    assert (len(bpy.data.objects), len(bpy.data.meshes)) == before
