"""Textures nothing draws, shrunk to one block (T-71)."""

from dataclasses import replace

import numpy as np

from builders import kn5_bytes, sample_tree
from stb_plus.build.kn5_trim import drawn_textures, placeholder, trim_undrawn
from stb_plus.core import (
    Material,
    Texture,
    decode_dds,
    encode_dds,
    read_info,
    read_kn5,
    write_kn5,
)


def _two_materials():
    """The sample file with a second material (`hidden.dds`) on its road mesh, which is
    then hidden, while the marker and trees keep `a.dds`."""
    kn5 = read_kn5(kn5_bytes(sample_tree()))
    big = np.zeros((64, 64, 3), np.uint8)
    textures = (Texture(1, "a.dds", encode_dds(big)), Texture(1, "hidden.dds", encode_dds(big)))
    extra = Material("hidden", "ksPerPixel", 0, False, 0, {}, {"txDiffuse": "hidden.dds"})
    road = kn5.root.children[0]
    mesh = replace(road.mesh, material_id=1, visible=False, renderable=False)
    root = replace(kn5.root, children=(replace(road, mesh=mesh), *kn5.root.children[1:]))
    return replace(kn5, textures=textures, materials=(*kn5.materials, extra), root=root)


def test_drawn_textures_are_those_of_meshes_that_draw():
    assert drawn_textures(_two_materials()) == {"a.dds"}


def test_undrawn_textures_shrink_and_everything_else_stays():
    kn5 = _two_materials()
    trimmed, saved = trim_undrawn(kn5)
    assert [t.name for t in trimmed.textures] == ["a.dds", "hidden.dds"]
    assert trimmed.textures[0] == kn5.textures[0]
    assert trimmed.textures[1].data == placeholder()
    assert saved == len(kn5.textures[1].data) - len(placeholder())
    assert trimmed.materials == kn5.materials
    assert trimmed.root is kn5.root
    # The file still writes and the stand-in decodes as a 4 x 4 grey texture.
    again = read_kn5(write_kn5(trimmed))
    assert read_info(again.textures[1].data).width == 4
    assert decode_dds(placeholder())[0][0, 0, :3].tolist() == [132, 130, 132]


def test_small_textures_and_fully_drawn_files_are_kept():
    kn5 = _two_materials()
    tiny = replace(kn5, textures=(kn5.textures[0], replace(kn5.textures[1], data=placeholder())))
    assert trim_undrawn(tiny) == (tiny, 0)
    plain = read_kn5(kn5_bytes(sample_tree()))
    assert trim_undrawn(plain)[1] == 0
