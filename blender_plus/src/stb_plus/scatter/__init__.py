"""Rule-based scatter: rocks, shrubs and grass placed on the built ground (FR-8).

Public entry point of the `scatter` category; no Blender dependency, and nothing
from `build`, so the build can call it. Placement probes the meshes the build made,
is the same for the same seed and inputs, and is merged into one mesh per kind per
centreline chunk.
"""

from stb_plus.scatter.bands import SPECIES, BandMix, MixLookup
from stb_plus.scatter.cards import CardView, atlas_rect, card_shape, fit_uvs, view_axes
from stb_plus.scatter.check import scatter_problems
from stb_plus.scatter.landforms import LANDFORMS, LandformLookup
from stb_plus.scatter.lods import FAR_SUFFIX, far_card
from stb_plus.scatter.looks import ScatterLook, look_of, looks_from
from stb_plus.scatter.merge import Layout, ScatterMesh, group_name, merge
from stb_plus.scatter.models import ModelError, read_obj, write_obj
from stb_plus.scatter.nearest_points import nearest
from stb_plus.scatter.nodes import (
    INDEX,
    KEEP,
    NODE_CONTRACT,
    NODE_GROUP,
    SCALE,
    VARIANT,
    YAW,
    NodeInput,
    ReadMesh,
    keep_numbers,
    node_contract_problems,
    scene_mesh,
)
from stb_plus.scatter.pack import DEFAULT_PACK, ScatterPack, load_scatter_pack
from stb_plus.scatter.place import BandLookup, ClassLookup, Placement, Site, place
from stb_plus.scatter.probe import GroundProbe, Probe
from stb_plus.scatter.region import (
    BY_DEFAULT,
    BY_LAND_COVER,
    BY_TAGS,
    PackChoice,
    Region,
    Regions,
    choose_pack,
    load_regions,
    region_from,
    track_tags,
)
from stb_plus.scatter.rules import RuleError, ScatterRule, ScatterSettings, settings_from
from stb_plus.scatter.run import ScatterBuild, build_scatter, placed, regional_scatter
from stb_plus.scatter.shapes import Shape, make_shape

__all__ = [
    "BY_DEFAULT",
    "BY_LAND_COVER",
    "BY_TAGS",
    "DEFAULT_PACK",
    "FAR_SUFFIX",
    "INDEX",
    "KEEP",
    "LANDFORMS",
    "NODE_CONTRACT",
    "NODE_GROUP",
    "SCALE",
    "SPECIES",
    "VARIANT",
    "YAW",
    "BandLookup",
    "BandMix",
    "CardView",
    "ClassLookup",
    "GroundProbe",
    "LandformLookup",
    "Layout",
    "MixLookup",
    "ModelError",
    "NodeInput",
    "PackChoice",
    "Placement",
    "Probe",
    "ReadMesh",
    "Region",
    "Regions",
    "RuleError",
    "ScatterBuild",
    "ScatterLook",
    "ScatterMesh",
    "ScatterPack",
    "ScatterRule",
    "ScatterSettings",
    "Shape",
    "Site",
    "atlas_rect",
    "build_scatter",
    "card_shape",
    "choose_pack",
    "far_card",
    "fit_uvs",
    "group_name",
    "keep_numbers",
    "load_regions",
    "load_scatter_pack",
    "look_of",
    "looks_from",
    "make_shape",
    "merge",
    "nearest",
    "node_contract_problems",
    "place",
    "placed",
    "read_obj",
    "region_from",
    "regional_scatter",
    "scatter_problems",
    "scene_mesh",
    "settings_from",
    "track_tags",
    "view_axes",
    "write_obj",
]
