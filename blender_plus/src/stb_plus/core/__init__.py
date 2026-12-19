"""Core library: AC1 readers, the kn5 writer and geometry helpers, with no Blender dependency.

Public entry point of the `core` category; other code imports only from here.
"""

from stb_plus.core.ai import AiLine, read_ai
from stb_plus.core.binary import FormatError
from stb_plus.core.dds import DdsInfo, check_dds, decode_dds, read_info
from stb_plus.core.dds_encode import encode_dds
from stb_plus.core.ini import IniError, Section, parse_ini
from stb_plus.core.kn5 import NODE_DUMMY, NODE_MESH, Kn5, Material, Mesh, Node, Texture, read_kn5
from stb_plus.core.kn5_writer import MAX_MESH_VERTICES, write_kn5
from stb_plus.core.naming import (
    BUILTIN_SURFACES,
    ROLE_PHYSICS,
    MarkerName,
    MeshName,
    classify_marker,
    classify_mesh,
)
from stb_plus.core.package import PackageError, PlacedModel, TrackPackage, load_package
from stb_plus.core.packs import (
    ALLOWED_LICENCES,
    MANIFEST,
    PackTexture,
    StylePack,
    build_texture,
    load_pack,
    pack_problems,
)
from stb_plus.core.paint import TextureRecipe, recipe_from, renormalise, shrink
from stb_plus.core.png import read_png
from stb_plus.core.png_write import encode_png
from stb_plus.core.source import PackageSource, SourceError, open_source
from stb_plus.core.surface_index import Hit, Hits, SurfaceIndex, triangles_of
from stb_plus.core.surface_layers import LayeredSurface

__all__ = [
    "ALLOWED_LICENCES",
    "BUILTIN_SURFACES",
    "MANIFEST",
    "MAX_MESH_VERTICES",
    "NODE_DUMMY",
    "NODE_MESH",
    "ROLE_PHYSICS",
    "AiLine",
    "DdsInfo",
    "FormatError",
    "Hit",
    "Hits",
    "IniError",
    "Kn5",
    "LayeredSurface",
    "MarkerName",
    "Material",
    "Mesh",
    "MeshName",
    "Node",
    "PackTexture",
    "PackageError",
    "PackageSource",
    "PlacedModel",
    "Section",
    "SourceError",
    "StylePack",
    "SurfaceIndex",
    "Texture",
    "TextureRecipe",
    "TrackPackage",
    "build_texture",
    "check_dds",
    "classify_marker",
    "classify_mesh",
    "decode_dds",
    "encode_dds",
    "encode_png",
    "load_pack",
    "load_package",
    "open_source",
    "pack_problems",
    "parse_ini",
    "read_ai",
    "read_info",
    "read_kn5",
    "read_png",
    "recipe_from",
    "renormalise",
    "shrink",
    "triangles_of",
    "write_kn5",
]
