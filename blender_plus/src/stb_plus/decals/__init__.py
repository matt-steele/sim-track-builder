"""Ground decals: flat dressing of debris draped on the ground round stamped objects.

Public entry point of the `decals` category; no Blender dependency. After the scatter
is placed and stamps the ground (`build.ground_stamps`), the places where objects meet
the ground (their footprints, by stamp kind) are known. The pack's decal rules
(`scatter.decals_from`) scatter small cut-out quads there, cut from one atlas and drawn
with `ksPerPixelAT_NM`: pebbles round rocks, twigs under shrubs, grit against walls.
They are placed on the final ground (never on the road), lie a hair above it with the
ground's own normal, and are merged per plan area (`mesh`), one draw call each.
"""

from stb_plus.decals.atlas import Atlas, render_atlas
from stb_plus.decals.build import decal_dressing
from stb_plus.decals.mesh import decal_meshes
from stb_plus.decals.place import DecalPlacement, place_decals

__all__ = [
    "Atlas",
    "DecalPlacement",
    "decal_dressing",
    "decal_meshes",
    "place_decals",
    "render_atlas",
]
