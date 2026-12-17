"""A run-off surface's kn5 material and textures from its recipe (T-58, FR-13)."""

from dataclasses import replace

import pytest

from runoff_builders import square_area, straight_edges
from stb_plus.core import read_info
from stb_plus.library import SamplerSource
from stb_plus.runoff import build_runoff, material_name, surface_material, surface_textures
from stb_plus.runoff.material import _texture_bytes, texture_name


@pytest.fixture(scope="module")
def gravel():
    areas = [square_area("1GRAVEL0", "GRAVEL", (6.0, 10.0), 6.0)]
    return build_runoff(areas, straight_edges()).surfaces[0]


def test_material_follows_the_recipe_with_the_atlas_detail_scale(gravel):
    material = surface_material(gravel)
    assert material_name(gravel) == material.name == "polish_gravel"
    assert material.shader == "ksPerPixelMultiMap_NMDetail"
    assert material.properties["detailUVMultiplier"] == gravel.atlas.detail_multiplier
    assert list(material.samplers) == list(gravel.material.samplers)
    assert material.sampler_slots == {s: i for i, s in enumerate(gravel.material.samplers)}


def test_textures_embed_the_macro_pack_scans_and_one_block_flats(gravel):
    textures = {t.name: t.data for t in surface_textures(gravel)}
    assert set(textures) == set(surface_material(gravel).samplers.values())
    macro = read_info(textures["polish_gravel_diffuse.dds"])
    assert (macro.width, macro.fourcc) == (gravel.atlas.px, b"DXT5")
    pack = gravel.packs["surfaces_runoff"].textures["gravelTrap"].data
    assert textures["polish_gravel_detail.dds"] == pack
    flat = read_info(textures[texture_name(gravel, "txNormal")])
    assert (flat.width, flat.fourcc) == (4, b"DXT1")
    assert texture_name(gravel, "txNormal") == "polish_flat_8080ffff.dds"


def test_flat_colours_with_alpha_keep_it_and_unknown_track_textures_fail(gravel):
    clear = _texture_bytes(gravel, SamplerSource(flat=(10, 20, 30, 0)))
    assert read_info(clear).fourcc == b"DXT5"
    with pytest.raises(ValueError, match="no texture"):
        _texture_bytes(gravel, SamplerSource(track="mask"))
    assert replace(gravel, macro=gravel.macro).style.prefix == "polish_gravel_"
