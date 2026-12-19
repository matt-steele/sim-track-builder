"""Species library: LOD chains and baked impostor atlases for the vegetation of a pack.

Public entry point of the `species` category (STBG-14); no Blender dependency, so the
bake runs headless in CI. A species is one plant model of a scatter pack; its LOD
chain is its near mesh, a cheaper far card where it has one, and an impostor atlas
baked by a small software renderer (`raster`) from the near mesh and the pack's
diffuse texture. The grass blade (`blade`) is a species of its own, its normals taken
from a cylinder. `write_library` writes the `.glb` meshes, the `.png` atlases and a
`species.json` record in the names the .stbg package uses; `stb-plus species` runs it.
"""

from stb_plus.species.atlas import (
    DEFAULT_CELL_PX,
    DEFAULT_GRID,
    AtlasSpec,
    cell_direction,
    octahedral_direction,
    view_axes,
)
from stb_plus.species.blade import grass_blade
from stb_plus.species.chain import Lod, Species, blade_species, region_species
from stb_plus.species.impostor import Atlas, bake_atlas
from stb_plus.species.library import RECORD_FILE, record, write_library
from stb_plus.species.run import build_library, library_species

__all__ = [
    "DEFAULT_CELL_PX",
    "DEFAULT_GRID",
    "RECORD_FILE",
    "Atlas",
    "AtlasSpec",
    "Lod",
    "Species",
    "bake_atlas",
    "blade_species",
    "build_library",
    "cell_direction",
    "grass_blade",
    "library_species",
    "octahedral_direction",
    "record",
    "region_species",
    "view_axes",
    "write_library",
]
