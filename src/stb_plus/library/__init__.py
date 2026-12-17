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
    "catalogue_problems",
    "load_catalogue",
]
