"""Ground layer bakes: tileable litter geometry for the terrain packs' layer textures.

Public entry point of the `litter` category; no Blender dependency. A terrain pack
texture with a `bake` block is not a photo scan: it is baked in Blender from real
geometry (stones, sticks, flakes and clumps lying on a CC0 scan's own relief), so the
pebbles, needles and plates have real shape, contact shade and a matching normal.
This category holds the engine-free parts of that offline chore: the recipe
(`litter_recipe`), the piece shapes and their tileable layout (`litter_mesh`), the
scan's relief as a ground mesh (`ground_mesh`), and the finishing steps (cavity
shade, the build's normal convention, PNG bytes). `stb_plus.blender.ground_bake`
does the bakes; `scripts/assets/build_ground_pack.sh` runs the chore.
"""

from stb_plus.litter.finish import dx_normal, encode_png, with_cavity
from stb_plus.litter.ground import Relief, ground_mesh, sample_heights
from stb_plus.litter.layout import LitterMesh, litter_mesh
from stb_plus.litter.recipe import Cracks, LitterRecipe, Piece, litter_recipe
from stb_plus.litter.shapes import SHAPES, piece_shape

__all__ = [
    "SHAPES",
    "Cracks",
    "LitterMesh",
    "LitterRecipe",
    "Piece",
    "Relief",
    "dx_normal",
    "encode_png",
    "ground_mesh",
    "litter_mesh",
    "litter_recipe",
    "piece_shape",
    "sample_heights",
    "with_cavity",
]
