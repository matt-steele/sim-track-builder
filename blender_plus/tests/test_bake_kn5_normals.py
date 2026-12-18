"""Baked normal maps handed to the kn5's materials (FR-33)."""

from __future__ import annotations

import numpy as np

from stb_plus.bake import NORMAL_SAMPLER, models_with_normals, with_normals
from stb_plus.core import Kn5, Material, Node, Texture, decode_dds


def _material(name: str, samplers: dict[str, str]) -> Material:
    return Material(name, "ksPerPixelNM", 0, False, 0, {}, samplers)


def _kn5() -> Kn5:
    textures = (Texture(1, "old_nm.dds", b"old"), Texture(1, "colour.dds", b"colour"))
    materials = (
        _material("wall", {"txDiffuse": "colour.dds", NORMAL_SAMPLER: "old_nm.dds"}),
        _material("post", {"txDiffuse": "colour.dds"}),
    )
    return Kn5(6, None, textures, materials, Node(1, "root", True))


def test_a_baked_map_becomes_its_materials_normal_texture():
    tilted = np.full((8, 8, 3), (100, 128, 240), dtype=np.uint8)
    kn5, served = with_normals(_kn5(), {"wall": tilted, "post": tilted, "elsewhere": tilted})
    # Only the material with a normal slot is served; the map it had is left out.
    assert served == ["wall"]
    wall, post = kn5.materials
    assert wall.samplers[NORMAL_SAMPLER] == "polish_wall_nm.dds"
    assert post.samplers == {"txDiffuse": "colour.dds"}
    assert [t.name for t in kn5.textures] == ["colour.dds", "polish_wall_nm.dds"]
    pixels = decode_dds(kn5.textures[1].data)[0]
    assert np.abs(pixels[:, :, :3].astype(int) - (100, 128, 240)).max() <= 8


def test_a_shared_old_map_stays_and_nothing_served_changes_nothing():
    kn5 = _kn5()
    shared = _material("gate", {NORMAL_SAMPLER: "old_nm.dds"})
    both = Kn5(6, None, kn5.textures, (*kn5.materials, shared), kn5.root)
    flat = np.full((4, 4, 3), (128, 128, 255), dtype=np.uint8)
    again, served = with_normals(both, {"wall": flat})
    assert served == ["wall"]
    assert "old_nm.dds" in [t.name for t in again.textures]
    untouched, none = with_normals(kn5, {"post": flat})
    assert untouched is kn5
    assert none == []


def test_every_kn5_of_a_package_gets_its_maps_and_each_material_is_named_once():
    # FR-33: the build's compose step hands the bake's maps to every model of the package.
    tilted = np.full((8, 8, 3), (100, 128, 240), dtype=np.uint8)
    plain = Kn5(6, None, (), (_material("post", {}),), Node(1, "root", True))
    models = [("a.kn5", _kn5()), ("b.kn5", _kn5()), ("c.kn5", plain)]
    done, served = models_with_normals(models, {"wall": tilted})
    assert served == ["wall"]
    assert [file for file, _ in done] == ["a.kn5", "b.kn5", "c.kn5"]
    for _, kn5 in done[:2]:
        assert kn5.materials[0].samplers[NORMAL_SAMPLER] == "polish_wall_nm.dds"
    assert done[2][1] is plain
    # No maps: the models are handed back as they were.
    assert models_with_normals(models, {}) == (models, [])
