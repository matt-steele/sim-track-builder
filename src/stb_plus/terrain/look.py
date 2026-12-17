"""The terrain's paint job in one call: UVs, layer mask, material and textures."""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.core import Material, StylePack, Texture
from stb_plus.terrain.build import TerrainBuild
from stb_plus.terrain.material import TerrainLook, terrain_material, terrain_textures
from stb_plus.terrain.paint import MASK_PX, MacroFrame, layer_mask, square_frame


@dataclass(frozen=True)
class TerrainPaint:
    """How the terrain is drawn.

    Attributes:
        frame: the plan square the UVs map onto.
        uvs: (n, 2) UVs of the terrain's vertices.
        mask: uint8 (MASK_PX, MASK_PX, 4) layer weights, row 0 at v = 0.
        material: the terrain material.
        textures: the textures it adds to the kn5.
        pack: the style pack the land layers come from (its licence ships too).

    """

    frame: MacroFrame
    uvs: np.ndarray = field(repr=False)
    mask: np.ndarray = field(repr=False)
    material: Material = field(repr=False)
    textures: list[Texture] = field(repr=False)
    pack: StylePack = field(repr=False)


def paint_terrain(terrain: TerrainBuild, look: TerrainLook, side: int = MASK_PX) -> TerrainPaint:
    """The UVs, mask, material and textures for `terrain` drawn with `look`.

    The UVs use the editor's ground frame when `look` knows it, so the editor's macro
    colour carries on across the seam; otherwise a square holding the whole terrain.
    """
    xz = terrain.positions[:, [0, 2]]
    frame = look.editor.frame if look.editor is not None else square_frame(xz)
    mask = layer_mask(frame, terrain.hull, terrain.land_cover, side)
    return TerrainPaint(
        frame,
        frame.uv(xz[:, 0], xz[:, 1]),
        mask,
        terrain_material(look),
        terrain_textures(look, mask),
        look.pack,
    )
