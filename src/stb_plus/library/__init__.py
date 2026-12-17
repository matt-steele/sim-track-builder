"""Asset library: material recipes on stock AC1 shaders, regional packs and trackside models.

Public entry point of the `library` category; no Blender dependency. Nothing in the
build uses the library yet: it is a catalogue the terrain, scatter, edge and props
stages pick from (docs/reference/ explains the choices). Own-work models are built
from code by `build_model`; their meshes name catalogue materials. Reference imagery for
look development (`assets/reference/`) is read by `load_reference` and checked by
`reference_problems`.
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
from stb_plus.library.reference import (
    REFERENCE_DIR,
    REFERENCE_MANIFEST,
    Reference,
    ReferenceImage,
    ReferenceLink,
    crop_box,
    load_reference,
)
from stb_plus.library.reference_check import (
    COMMITTED_LICENCES,
    MAX_IMAGE_BYTES,
    PRIVATE_LICENCE,
    reference_problems,
)
from stb_plus.library.shaders import ALPHA_SHADERS, SHADERS, ShaderSpec
from stb_plus.library.signs import CONTACT_SHADOW_PX, GENERATED, GeneratedTexture
from stb_plus.library.textures import build_library_texture, shrink_to

__all__ = [
    "ALPHA_SHADERS",
    "ANY_REGION",
    "CATALOGUE",
    "COMMITTED_LICENCES",
    "CONTACT_SHADOW_PX",
    "GENERATED",
    "LIBRARY_DIR",
    "LOW_SUFFIX",
    "MAX_IMAGE_BYTES",
    "MODELS",
    "PACKS",
    "PRIVATE_LICENCE",
    "PROPS_GROUP",
    "REFERENCE_DIR",
    "REFERENCE_MANIFEST",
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
    "Reference",
    "ReferenceImage",
    "ReferenceLink",
    "SamplerSource",
    "ShaderSpec",
    "build_gantry",
    "build_library_texture",
    "build_model",
    "catalogue_problems",
    "crop_box",
    "load_catalogue",
    "load_reference",
    "reference_problems",
    "shrink_to",
    "to_obj",
]
