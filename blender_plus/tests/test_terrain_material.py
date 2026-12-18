"""Ground materials, textures and the one-call paint job (T-79, T-82; FR-8, FR-9, FR-13)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.build import STOCK_SHADERS
from stb_plus.core import Material, decode_dds
from stb_plus.terrain import (
    MATERIAL_NAME,
    EditorGround,
    MacroFrame,
    TerrainSources,
    baked_textures,
    build_terrain,
    default_terrain_look,
    ground_material,
    paint_terrain,
    terrain_frame,
    terrain_look,
)
from stb_plus.terrain.ground import MACRO_MEAN
from stb_plus.terrain.material import (
    EDITOR_MACRO_NAME,
    EDITOR_MASK_NAME,
    MACRO_NAME,
    MASK_NAME,
    NORMAL_NAME,
    layer_texture_name,
    painted_textures,
    shared_textures,
)
from terrain_builders import sheet

EDITOR = Material(
    name="grass",
    shader="ksMultilayer_fresnel_nm",
    blend_mode=0,
    alpha_tested=False,
    depth_mode=0,
    properties={"ksAmbient": 0.6, "multR": 0.1, "multG": 0.1, "multB": 0.1, "multA": 0.1},
    samplers={
        "txDiffuse": "land_macro.dds",
        "txMask": "land_mask.dds",
        "txDetailR": "grass.dds",
        "txDetailG": "grass.dds",
        "txDetailB": "grass.dds",
        "txDetailA": "grass.dds",
        "txDetailNM": "grass_nm.dds",
    },
    sampler_slots={"txDiffuse": 0, "txMask": 1, "txDetailNM": 21},
)
FRAME = MacroFrame(-2048.0, -2048.0, 4096.0)


def test_each_region_has_its_own_pack_and_others_get_the_default():
    arid, temperate = terrain_look("arid"), terrain_look("temperate")
    assert arid.pack.name == "tier2_terrain_arid"
    assert arid.unknown_layer == "bare"
    assert temperate.unknown_layer == "grass"
    assert arid.tint[0] > arid.tint[2]  # the desert's warm cast
    assert temperate.tint == (1.0, 1.0, 1.0)
    # Landforms (T-98): pale wash beds in the desert, damp dark ones in the green.
    assert arid.landform.wash_tone[0] > 1.0 > temperate.landform.wash_tone[0]
    assert arid.landform.patch_cover > 0.0
    assert terrain_look("lunar").pack.name == temperate.pack.name
    assert default_terrain_look().pack.name == temperate.pack.name
    for look in (arid, temperate):
        assert {"near", "grass", "scrub", "bare", "detailNormal"} <= set(look.pack.textures)


def test_terrain_material_tiles_each_scan_at_its_real_size():
    look = terrain_look("arid")
    frame = MacroFrame(0.0, 0.0, 2000.0)
    material = ground_material(look, frame, None)
    assert material.name == MATERIAL_NAME
    assert material.shader in STOCK_SHADERS
    assert material.samplers["txDiffuse"] == MACRO_NAME
    assert material.samplers["txMask"] == MASK_NAME
    assert material.samplers["txDetailR"] == layer_texture_name("editor")
    assert material.samplers["txDetailNM"] == NORMAL_NAME
    assert material.properties["multA"] == 1.0 / look.pack.textures["bare"].tile_m
    assert material.properties["detailNMMult"] == pytest.approx(1000.0)
    assert material.properties["magicMult"] == pytest.approx(1.0 / MACRO_MEAN)
    assert material.sampler_slots["txDetailNM"] == 21


def test_editor_material_keeps_its_name_and_lighting_with_the_regions_layers():
    look = terrain_look("arid", EditorGround(EDITOR, FRAME, "track.kn5"))
    material = ground_material(look, FRAME, EDITOR)
    assert material.name == "grass"
    assert material.properties["ksAmbient"] == 0.6
    assert material.samplers["txDiffuse"] == EDITOR_MACRO_NAME
    assert material.samplers["txMask"] == EDITOR_MASK_NAME
    assert material.samplers["txDetailG"] == layer_texture_name("grass")
    assert material.properties["multR"] == 1.0 / look.pack.textures["near"].tile_m
    assert material.sampler_slots["txDetailA"] == 5
    assert material.sampler_slots["txDetailNM"] == 21


def test_textures_decode_and_the_mask_keeps_its_alpha():
    look = terrain_look("temperate")
    shared = shared_textures(look)
    assert [t.name for t in shared][-1] == NORMAL_NAME
    assert len(shared) == 5
    mask = np.zeros((8, 8, 4), dtype=np.uint8)
    mask[..., 3] = 200
    macro = np.full((8, 8, 3), 180, dtype=np.uint8)
    painted = painted_textures((MASK_NAME, MACRO_NAME), mask, macro)
    assert [t.name for t in painted] == [MASK_NAME, MACRO_NAME]
    assert abs(int(decode_dds(painted[0].data)[0][..., 3].mean()) - 200) <= 2
    for texture in shared + painted:
        assert decode_dds(texture.data)


def test_terrain_frame_holds_every_point_in_whole_tiles_from_the_anchor():
    points = np.array([[-1787.0, -1650.0], [1787.0, 1720.0]])
    frame = terrain_frame(points, FRAME, 2.5)
    assert frame.x0 <= -1787.0
    assert frame.z0 <= -1650.0
    assert frame.x0 + frame.size_m >= 1787.0
    assert frame.z0 + frame.size_m >= 1720.0
    assert ((frame.x0 - FRAME.x0) / 2.5) == pytest.approx(round((frame.x0 - FRAME.x0) / 2.5))
    assert (frame.size_m / 2.5) == pytest.approx(round(frame.size_m / 2.5))
    alone = terrain_frame(points, None, 2.0)
    assert alone.x0 == -1788.0
    with pytest.raises(ValueError, match="positive"):
        terrain_frame(points, None, 0.0)


def test_paint_frames_the_whole_terrain_and_restyles_the_editors_ground():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4)
    terrain = build_terrain([ground], TerrainSources())
    look = terrain_look("arid", EditorGround(EDITOR, FRAME, "track.kn5"))
    paint = paint_terrain(terrain, look, [ground], side=16)
    assert paint.uvs.shape == (len(terrain.positions), 2)
    assert paint.uvs.min() >= 0.0
    assert paint.uvs.max() <= 1.0
    assert paint.mask.shape == (16, 16, 4)
    names = {t.name for t in paint.textures}
    assert set(paint.material.samplers.values()) <= names
    assert paint.editor is not None
    assert paint.editor.model == "track.kn5"
    assert paint.editor.material.name == "grass"
    assert {t.name for t in paint.editor.textures} == {EDITOR_MASK_NAME, EDITOR_MACRO_NAME}
    assert set(paint.editor.material.samplers.values()) <= names | {
        EDITOR_MASK_NAME,
        EDITOR_MACRO_NAME,
    }


def test_paint_without_an_editor_ground_paints_the_terrain_alone():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4)
    terrain = build_terrain([ground], TerrainSources())
    paint = paint_terrain(terrain, default_terrain_look(), [ground], side=8)
    assert paint.editor is None
    assert paint.uvs.max() <= 1.0


def test_the_relief_normal_map_is_baked_only_when_it_is_asked_for():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4)
    terrain = build_terrain([ground], TerrainSources())
    paint = paint_terrain(terrain, default_terrain_look(), [ground], side=8)
    assert terrain.work is not None
    assert "relief_normal" not in vars(paint)
    baked = paint.relief_normal
    assert baked is not None
    assert baked.shape == (8, 8, 4)
    assert paint.relief_normal is baked
    # The preset's cap makes it smaller; it never passes the mask's side.
    assert replace(paint, relief_px=4).relief_normal.shape == (4, 4, 4)
    assert replace(paint, relief_px=64).relief_normal.shape == (8, 8, 4)
    flat = paint_terrain(replace(terrain, work=None), default_terrain_look(), [ground], side=8)
    assert flat.relief is None
    assert flat.relief_normal is None


def test_baked_slots_replace_the_terrains_mask_and_macro_only():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4)
    paint = paint_terrain(
        build_terrain([ground], TerrainSources()), default_terrain_look(), [ground], side=8
    )
    mask = np.full((8, 8, 4), (255, 0, 0, 64), dtype=np.uint8)
    macro = np.full((8, 8, 3), (40, 90, 160), dtype=np.uint8)
    textures = baked_textures(paint.textures, {"txMask": mask, "txDiffuse": macro})
    assert [t.name for t in textures] == [t.name for t in paint.textures]
    changed = {
        t.name for t, old in zip(textures, paint.textures, strict=True) if t.data != old.data
    }
    assert changed == {MASK_NAME, MACRO_NAME}
    by_name = {t.name: decode_dds(t.data)[0] for t in textures}
    assert by_name[MASK_NAME][0, 0, 3] == 64
    assert np.abs(by_name[MACRO_NAME][0, 0, :3].astype(int) - (40, 90, 160)).max() <= 8
