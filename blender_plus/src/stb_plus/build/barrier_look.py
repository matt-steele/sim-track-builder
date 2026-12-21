"""What the editor's barrier meshes are polished with: the Track Polish materials.

The editor builds every barrier shape (TP-FR-45); this stage only swaps the plain
editor materials of its `WALLDETAIL` meshes for polished ones. Galvanised steel
(rails, posts) and rubber (tyres) are the edges pack's textures with normal maps;
the urethane parts (the tyre wall's black facing, the red standoffs, the grey crash
layer) are small generated textures, which are plain colour with a grain.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.edge_look import BASE_PROPERTIES, TEXTURE_KIND, TEXTURE_PREFIX
from stb_plus.core import Material, Texture
from stb_plus.core.dds_encode import encode_dds

DETAIL_PREFIX = "WALLDETAIL"
"""Start of the name of every drawn barrier mesh the editor writes (`scene/wall.rs`)."""
SHEET_BAND_MAX_V = 0.4
"""Below this v a tyre wall's triangles are the urethane facing (`tyres.rs` `SHEET_V`)."""
BOLT_BAND_MAX_V = 0.5
"""From `SHEET_BAND_MAX_V` to here (the texture's top half ends) are the bolt heads (`BOLT_V`)."""
URETHANE_SIDE_PX = 64
"""Side of a generated urethane texture, pixels (a power of two, for mipmapped BC1)."""
GRAIN_LEVELS = 6.0
"""Peak brightness variation of the urethane grain, out of 255."""
GRAIN_SEED = 20261221
"""Seed of the urethane grain, so an export is the same every time."""
URETHANE_SPECULAR = 0.25
"""Urethane is a little glossy, so bolt heads and edges catch the light."""
URETHANE_SPECULAR_EXP = 14.0
"""Tightness of the urethane highlight."""
URETHANE_COLOURS = {
    "black": (24, 24, 27),
    "red": (172, 32, 28),
    "grey": (122, 124, 128),
}
"""Diffuse colour of each urethane variant."""


@dataclass(frozen=True)
class Part:
    """One polished part of an editor material's meshes.

    `material` names the polished material. A `band` of v (low, high) picks the
    triangles it takes (None: all). `boxed` says to project the pack texture by position
    in metres (steel and rubber), rather than keep the editor's UVs.
    """

    material: str
    band: tuple[float, float] | None = None
    boxed: bool = False


POLISHED_PARTS: dict[str, tuple[Part, ...]] = {
    "wall_armco": (Part("polish_steel", boxed=True),),
    "wall_tyrewall": (
        Part("polish_urethane_black", (0.0, SHEET_BAND_MAX_V)),
        Part("polish_steel", (SHEET_BAND_MAX_V, BOLT_BAND_MAX_V), boxed=True),
        Part("polish_tyres", (BOLT_BAND_MAX_V, 1.0), boxed=True),
    ),
    "wall_standoff": (Part("polish_urethane_red"),),
    "wall_crash": (Part("polish_urethane_grey"),),
}
"""Each editor wall material's polished parts."""


def urethane_texture_name(variant: str) -> str:
    """The embedded texture name of a urethane variant (`polish_urethane_red.dds`)."""
    return f"{TEXTURE_PREFIX}urethane_{variant}.dds"


def urethane_texture(variant: str) -> Texture:
    """A small seamless urethane texture: `variant`'s colour with a faint grain."""
    rng = np.random.default_rng(GRAIN_SEED)
    grain = rng.uniform(-GRAIN_LEVELS, GRAIN_LEVELS, (URETHANE_SIDE_PX, URETHANE_SIDE_PX, 1))
    colour = np.array(URETHANE_COLOURS[variant], dtype=np.float64)
    image = np.clip(colour + grain, 0, 255).astype(np.uint8)
    return Texture(TEXTURE_KIND, urethane_texture_name(variant), encode_dds(image))


def urethane_material(variant: str) -> Material:
    """The kn5 material of a urethane variant: stock `ksPerPixel`, matte-ish, not cut out."""
    name = urethane_texture_name(variant)
    properties = BASE_PROPERTIES | {
        "ksSpecular": URETHANE_SPECULAR,
        "ksSpecularEXP": URETHANE_SPECULAR_EXP,
    }
    return Material(
        name=f"polish_urethane_{variant}",
        shader="ksPerPixel",
        blend_mode=0,
        alpha_tested=False,
        depth_mode=0,
        properties=properties,
        samplers={"txDiffuse": name},
        sampler_slots={"txDiffuse": 0},
    )
