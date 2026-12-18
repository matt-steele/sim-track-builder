"""The ground's paint job in one call: frames, UVs, masks, macros, materials and textures.

The terrain gets a UV frame of its own that holds all of it, so no vertex reads its
mask or macro from outside the texture (the editor's 4,096 m frame is too small for
a terrain that reaches 1.2 km past a large ground). The frame's origin and side are
whole numbers of detail-normal tiles from the editor's frame, so the normal map's
grain carries on across the seam. The editor's ground keeps its own UVs (they belong
to the physics meshes) and gets a mask and macro painted for its frame from the same
field, so both sides of the seam show the same ground.
"""

from __future__ import annotations

import math
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field, replace
from functools import cached_property

import numpy as np

from stb_plus.core import Material, StylePack, Texture, encode_dds
from stb_plus.terrain.border import Piece
from stb_plus.terrain.build import PAINT_PX, TerrainBuild
from stb_plus.terrain.ground import GroundField
from stb_plus.terrain.horizon import (
    HORIZON_TEXTURE,
    horizon_colour,
    horizon_material,
    layer_colours,
)
from stb_plus.terrain.landform import landform
from stb_plus.terrain.material import (
    EDITOR_MACRO_NAME,
    EDITOR_MASK_NAME,
    MACRO_NAME,
    MASK_NAME,
    NORMAL_ROLE,
    TEXTURE_KIND,
    TerrainLook,
    ground_material,
    painted_textures,
    shared_textures,
)
from stb_plus.terrain.normal_bake import bake_relief_normal
from stb_plus.terrain.paint import MacroFrame, square_frame
from stb_plus.terrain.relief import ground_relief, surface_samples
from stb_plus.terrain.stamps import Footprints, StampLook, stamped
from stb_plus.terrain.work_masks import on_landform
from stb_plus.terrain.working import WorkingGrid


@dataclass(frozen=True)
class EditorPaint:
    """The editor's ground restyled: its material re-pointed and the textures it adds.

    Attributes:
        material: the editor's ground material with the region's layers, same name.
        textures: its new mask and macro colour (the shared layers ship with the terrain).
        model: the file of the model whose kn5 holds the material.
        frame: the editor's UV frame its mask and macro are painted over, or None.
        painted: its uint8 (mask, macro) before encoding, for stamps; None when unknown.

    """

    material: Material = field(repr=False)
    textures: list[Texture] = field(repr=False)
    model: str = ""
    frame: MacroFrame | None = None
    painted: tuple[np.ndarray, np.ndarray] | None = field(default=None, repr=False)


@dataclass(frozen=True)
class TerrainPaint:
    """How the terrain is drawn.

    Attributes:
        frame: the plan square the UVs map onto.
        uvs: (n, 2) UVs of the terrain's vertices.
        mask: uint8 (side, side, 4) layer weights, row 0 at v = 0.
        material: the terrain material.
        textures: the textures it adds to the kn5 (the shared layers included).
        pack: the style pack the land layers come from (its licence ships too).
        editor: the editor's ground restyled to match, or None without one.
        relief: what the relief normal map is baked from (the eroded working grid
            and samples of the built meshes); None when the terrain was not eroded.
        relief_px: side of the relief normal map, texels (`TerrainPart.relief_px`, the
            preset's cap); None bakes it at the mask's side.
        macro: uint8 (side, side, 3) macro colour before encoding, for stamps; None
            when unknown (the horizon's).
        stamps: what each kind of object does to the ground round it (the region's).

    """

    frame: MacroFrame
    uvs: np.ndarray = field(repr=False)
    mask: np.ndarray = field(repr=False)
    material: Material = field(repr=False)
    textures: list[Texture] = field(repr=False)
    pack: StylePack = field(repr=False)
    editor: EditorPaint | None = field(default=None, repr=False)
    relief: tuple[WorkingGrid, np.ndarray] | None = field(default=None, repr=False)
    relief_px: int | None = None
    macro: np.ndarray | None = field(default=None, repr=False)
    stamps: Mapping[str, StampLook] = field(default_factory=dict, repr=False)

    @cached_property
    def relief_normal(self) -> np.ndarray | None:
        """uint8 (side, side, 4) normal map of the relief the mesh lost, at the UVs.

        Its side is `relief_px`, never past the mask's.

        Baked on first use (`normal_bake`), so a build that never draws it (the plain
        export: the kn5 has no slot for it yet) never pays for it. None when the
        terrain was not eroded.
        """
        if self.relief is None:
            return None
        work, points = self.relief
        side = min(self.relief_px or self.mask.shape[0], self.mask.shape[0])
        return bake_relief_normal(work, points, self.frame, side)


def terrain_frame(points_xz: np.ndarray, anchor: MacroFrame | None, tile_m: float) -> MacroFrame:
    """A square frame holding `points_xz` (kn5 x, z), in whole tiles from `anchor`'s origin.

    Without an anchor the tiles count from the plan's origin. Raises ValueError for
    a tile that is not positive.
    """
    if tile_m <= 0.0:
        raise ValueError(f"tile must be positive, got {tile_m}")
    tight = square_frame(points_xz)
    origin = (anchor.x0, anchor.z0) if anchor is not None else (0.0, 0.0)
    x0 = origin[0] + math.floor((tight.x0 - origin[0]) / tile_m) * tile_m
    z0 = origin[1] + math.floor((tight.z0 - origin[1]) / tile_m) * tile_m
    far = points_xz.max(axis=0)
    side = max(far[0] - x0, far[1] - z0)
    return MacroFrame(x0, z0, math.ceil(side / tile_m) * tile_m)


def paint_terrain(
    terrain: TerrainBuild, look: TerrainLook, ground: Sequence[Piece], side: int = PAINT_PX
) -> TerrainPaint:
    """The terrain and the editor's ground painted with `look`.

    `ground` is the editor's ground as (kn5 positions, triangles) pieces, which with
    the terrain give the relief the ambient occlusion and landforms come from (both
    sampled over their triangles, so long thin triangles leave no stripes). `side` is
    each mask and macro's side, a power of two.
    """
    # Step 1: the terrain's frame and the one field both grounds are painted from.
    xz = terrain.positions[:, [0, 2]]
    anchor = look.editor.frame if look.editor is not None else None
    frame = terrain_frame(xz, anchor, look.pack.textures[NORMAL_ROLE].tile_m)
    spacing = frame.size_m / side
    meshes = [(terrain.positions, terrain.triangles), *ground]
    points = np.vstack([surface_samples(p, t, spacing) for p, t in meshes])
    relief = ground_relief(frame, points, side)
    cover = replace(terrain.land_cover, unknown_layer=look.unknown_layer)
    # why: an eroded terrain's washes and curvature come from its working grid.
    masks = terrain.masks
    field_ = GroundField(
        terrain.hull, cover, relief, look.tint, verges=look.verges,
        landform=on_landform(landform(relief), masks), style=look.landform, flora=look.flora,
    )  # fmt: skip
    # Step 2: the terrain's mask, macro and material.
    mask, macro = field_.mask(frame, side), field_.macro(frame, side)
    textures = painted_textures((MASK_NAME, MACRO_NAME), mask, macro)
    material = ground_material(look, frame, None)
    # Step 3: the editor's ground, in its own frame.
    editor = None
    if look.editor is not None:
        names = (EDITOR_MASK_NAME, EDITOR_MACRO_NAME)
        own = look.editor.frame
        painted = (field_.mask(own, side), field_.macro(own, side))
        editor = EditorPaint(
            ground_material(look, own, look.editor.material),
            painted_textures(names, *painted), look.editor.model, own, painted,
        )  # fmt: skip
    uvs = frame.uv(xz[:, 0], xz[:, 1])
    # Step 4: what the relief normal map is baked from, kept for whoever draws it.
    lost = (terrain.work, points) if terrain.work is not None else None
    return TerrainPaint(
        frame, uvs, mask, material, textures + shared_textures(look), look.pack, editor, lost,
        macro=macro, stamps=look.stamps,
    )  # fmt: skip


def paint_horizon(horizon: TerrainBuild, look: TerrainLook) -> TerrainPaint:
    """The UVs, colour map, `ksPerPixel` material and texture of the horizon band.

    Its colours are the layers' means (`horizon.layer_colours`), mixed by land cover,
    so the band matches the ground's tone where it takes over.
    """
    cover = replace(horizon.land_cover, unknown_layer=look.unknown_layer)
    frame, uvs, colour = horizon_colour(
        replace(horizon, land_cover=cover), layer_colours(look.pack)
    )
    editor = look.editor.material if look.editor is not None else None
    texture = Texture(TEXTURE_KIND, HORIZON_TEXTURE, encode_dds(colour[:, :, :3], "BC1"))
    return TerrainPaint(frame, uvs, colour, horizon_material(editor), [texture], look.pack)


def stamped_paint(paint: TerrainPaint, footprints: Footprints) -> TerrainPaint:
    """`paint` with `footprints` stamped into its mask and macro and the editor's (`stamps`).

    Both frames are stamped from the same footprints, so the seam still matches. A
    paint without its raw macro (the horizon's) or without stamps comes back as it is.
    """
    if paint.macro is None or not paint.stamps:
        return paint
    # Step 1: the terrain's own frame.
    mask, macro = stamped((paint.mask, paint.macro), paint.frame, footprints, paint.stamps)
    fresh = painted_textures((MASK_NAME, MACRO_NAME), mask, macro)
    editor = paint.editor
    # Step 2: the editor's ground, in its frame, when it was painted here.
    if editor is not None and editor.frame is not None and editor.painted is not None:
        own = stamped(editor.painted, editor.frame, footprints, paint.stamps)
        names = (EDITOR_MASK_NAME, EDITOR_MACRO_NAME)
        editor = replace(editor, textures=painted_textures(names, *own), painted=own)
    by_name = {texture.name: texture for texture in fresh}
    textures = [by_name.get(texture.name, texture) for texture in paint.textures]
    return replace(paint, mask=mask, macro=macro, textures=textures, editor=editor)
