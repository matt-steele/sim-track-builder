"""Textures nothing draws, shrunk to one block (T-71).

The editor's kerb, wall and run-off textures stay in the kn5 because their physics
meshes keep their materials, but once this project's meshes cover those surfaces the
physics meshes are hidden (their `visible` and `renderable` flags cleared) and no
drawn mesh samples the textures any more. AC still loads every embedded texture, so
each such texture is replaced by a one-block grey DDS of the same name: the
materials, the meshes and every texture index stay as they are, and nothing drawn
changes. On Cholla that is 4 MB of the kn5.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.budgets import draws
from stb_plus.core import Kn5, encode_dds

PLACEHOLDER_SIDE = 4
"""Side of the stand-in texture, texels: one compression block."""
PLACEHOLDER_GREY = 128
"""Grey level of the stand-in texture (only seen if a hidden mesh were shown again)."""


def drawn_textures(kn5: Kn5) -> frozenset[str]:
    """Names of the textures that a material of some drawn mesh samples."""
    meshes = [node.mesh for node, _ in kn5.root.walk() if draws(node)]
    materials = {mesh.material_id for mesh in meshes if mesh is not None}
    return frozenset(
        name
        for index in materials
        if 0 <= index < len(kn5.materials)
        for name in kn5.materials[index].samplers.values()
    )


def placeholder() -> bytes:
    """The one-block grey BC1 DDS that stands in for a texture nothing draws."""
    grey = np.full((PLACEHOLDER_SIDE, PLACEHOLDER_SIDE, 3), PLACEHOLDER_GREY, dtype=np.uint8)
    return encode_dds(grey, "BC1")


def trim_undrawn(kn5: Kn5) -> tuple[Kn5, int]:
    """`kn5` with every texture no drawn mesh samples shrunk to `placeholder`.

    Returns the trimmed kn5 and the texture bytes it saved. A texture already
    smaller than the placeholder is kept.
    """
    # Step 1: what is drawn, and the stand-in for everything else.
    keep = drawn_textures(kn5)
    stand_in = placeholder()
    # Step 2: swap the bytes of each undrawn texture, keeping its name and place.
    textures = tuple(
        texture
        if texture.name in keep or len(texture.data) <= len(stand_in)
        else replace(texture, data=stand_in)
        for texture in kn5.textures
    )
    saved = sum(len(a.data) - len(b.data) for a, b in zip(kn5.textures, textures, strict=True))
    return replace(kn5, textures=textures), saved
