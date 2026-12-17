"""Rule-based scatter: rocks, shrubs and grass placed on the built ground (FR-8).

Public entry point of the `scatter` category; no Blender dependency, and nothing
from `build`, so the build can call it. Placement probes the meshes the build made,
is the same for the same seed and inputs, and is merged into one mesh per kind per
centreline chunk.
"""

from stb_plus.scatter.check import scatter_problems
from stb_plus.scatter.merge import ScatterMesh, group_name, merge
from stb_plus.scatter.pack import DEFAULT_PACK, ScatterPack, load_scatter_pack
from stb_plus.scatter.place import ClassLookup, Placement, Site, place
from stb_plus.scatter.probe import GroundProbe, Probe, nearest
from stb_plus.scatter.rules import RuleError, ScatterRule, ScatterSettings, settings_from
from stb_plus.scatter.run import ScatterBuild, build_scatter
from stb_plus.scatter.shapes import Shape, make_shape

__all__ = [
    "DEFAULT_PACK",
    "ClassLookup",
    "GroundProbe",
    "Placement",
    "Probe",
    "RuleError",
    "ScatterBuild",
    "ScatterMesh",
    "ScatterPack",
    "ScatterRule",
    "ScatterSettings",
    "Shape",
    "Site",
    "build_scatter",
    "group_name",
    "load_scatter_pack",
    "make_shape",
    "merge",
    "nearest",
    "place",
    "scatter_problems",
    "settings_from",
]
