"""Asset library: material recipes on stock AC1 shaders, regional packs and trackside models.

Public entry point of the `library` category; no Blender dependency. Nothing in the
build uses the library yet: it is a catalogue the terrain, scatter, edge and props
stages pick from (docs/reference/ explains the choices).
"""

from stb_plus.library.catalogue import (
    ANY_REGION,
    CATALOGUE,
    LIBRARY_DIR,
    PACKS,
    Catalogue,
    LibraryMaterial,
    SamplerSource,
    catalogue_problems,
    load_catalogue,
)
from stb_plus.library.shaders import ALPHA_SHADERS, SHADERS, ShaderSpec
from stb_plus.library.textures import build_library_texture, shrink_to

__all__ = [
    "ALPHA_SHADERS",
    "ANY_REGION",
    "CATALOGUE",
    "LIBRARY_DIR",
    "PACKS",
    "SHADERS",
    "Catalogue",
    "LibraryMaterial",
    "SamplerSource",
    "ShaderSpec",
    "build_library_texture",
    "catalogue_problems",
    "load_catalogue",
    "shrink_to",
]
