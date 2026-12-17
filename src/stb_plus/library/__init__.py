"""Asset library: material recipes on stock AC1 shaders, regional packs and trackside models.

Public entry point of the `library` category; no Blender dependency. Nothing in the
build uses the library yet: it is a catalogue the terrain, scatter, edge and props
stages pick from (docs/reference/ explains the choices). Own-work models are built
from code by `build_model`; their meshes name catalogue materials.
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
from stb_plus.library.mesh import UV_METRES, UV_PANEL, PropMesh
from stb_plus.library.models import (
    LOW_SUFFIX,
    MODELS,
    PROPS_GROUP,
    STRUCTURES_GROUP,
    Model,
    ModelSpec,
    build_gantry,
    build_model,
    to_obj,
)
from stb_plus.library.shaders import ALPHA_SHADERS, SHADERS, ShaderSpec
from stb_plus.library.signs import CONTACT_SHADOW_PX, GENERATED, GeneratedTexture
from stb_plus.library.textures import build_library_texture, shrink_to

__all__ = [
    "ALPHA_SHADERS",
    "ANY_REGION",
    "CATALOGUE",
    "CONTACT_SHADOW_PX",
    "GENERATED",
    "LIBRARY_DIR",
    "LOW_SUFFIX",
    "MODELS",
    "PACKS",
    "PROPS_GROUP",
    "SHADERS",
    "STRUCTURES_GROUP",
    "UV_METRES",
    "UV_PANEL",
    "Catalogue",
    "GeneratedTexture",
    "LibraryMaterial",
    "Model",
    "ModelSpec",
    "PropMesh",
    "SamplerSource",
    "ShaderSpec",
    "build_gantry",
    "build_library_texture",
    "build_model",
    "catalogue_problems",
    "load_catalogue",
    "shrink_to",
    "to_obj",
]
