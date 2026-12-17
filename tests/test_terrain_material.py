"""Terrain material, textures and the one-call paint job (FR-8, FR-9, FR-13)."""

import numpy as np

from stb_plus.build import STOCK_SHADERS
from stb_plus.core import Material, decode_dds
from stb_plus.terrain import (
    MATERIAL_NAME,
    EditorGround,
    MacroFrame,
    TerrainSources,
    build_terrain,
    default_terrain_look,
    paint_terrain,
    terrain_material,
    terrain_textures,
)
from stb_plus.terrain.material import MASK_NAME, layer_texture_name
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


def test_editor_material_is_copied_with_new_mask_and_land_layers():
    look = default_terrain_look(EditorGround(EDITOR, FRAME))
    material = terrain_material(look)
    assert material.name == MATERIAL_NAME
    assert material.shader in STOCK_SHADERS
    assert material.samplers["txDiffuse"] == "land_macro.dds"
    assert material.samplers["txDetailR"] == "grass.dds"
    assert material.samplers["txDetailNM"] == "grass_nm.dds"
    assert material.samplers["txMask"] == MASK_NAME
    assert material.samplers["txDetailA"] == layer_texture_name("bare")
    assert material.properties["multR"] == 0.1
    assert material.properties["multA"] == 1.0 / look.pack.textures["bare"].tile_m
    assert material.sampler_slots == EDITOR.sampler_slots


def test_without_an_editor_ground_the_material_is_complete_on_its_own():
    look = default_terrain_look()
    material = terrain_material(look)
    mask = np.zeros((8, 8, 4), dtype=np.uint8)
    names = {t.name for t in terrain_textures(look, mask)}
    assert set(material.samplers.values()) <= names
    assert material.shader in STOCK_SHADERS
    assert material.sampler_slots["txDetailNM"] == 21


def test_textures_decode_and_the_mask_keeps_its_alpha():
    mask = np.zeros((8, 8, 4), dtype=np.uint8)
    mask[..., 3] = 200
    textures = terrain_textures(default_terrain_look(EditorGround(EDITOR, FRAME)), mask)
    assert len(textures) == 4
    first = decode_dds(textures[0].data)[0]
    assert textures[0].name == MASK_NAME
    assert abs(int(first[..., 3].mean()) - 200) <= 2
    for texture in textures:
        assert decode_dds(texture.data)


def test_paint_gives_every_vertex_a_uv_in_the_editors_frame():
    ground = sheet((0.0, 40.0, -40.0, 0.0), 4)
    terrain = build_terrain([ground], TerrainSources())
    paint = paint_terrain(terrain, default_terrain_look(EditorGround(EDITOR, FRAME)), side=16)
    assert paint.frame == FRAME
    assert paint.uvs.shape == (len(terrain.positions), 2)
    assert paint.uvs[0].tolist() == FRAME.uv(*terrain.positions[0, [0, 2]]).ravel().tolist()
    assert paint.mask.shape == (16, 16, 4)


def test_paint_without_an_editor_frames_the_whole_terrain():
    terrain = build_terrain([sheet((0.0, 40.0, -40.0, 0.0), 4)], TerrainSources())
    paint = paint_terrain(terrain, default_terrain_look(), side=8)
    assert paint.uvs.min() >= 0.0
    assert paint.uvs.max() <= 1.0
