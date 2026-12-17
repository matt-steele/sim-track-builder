"""Rule-based scatter: rocks, shrubs and grass placed on the built ground (FR-8).

Public entry point of the `scatter` category; no Blender dependency, and nothing
from `build`, so the build can call it. Placement probes the meshes the build made
and is the same for the same seed and inputs.
"""

from stb_plus.scatter.place import ClassLookup, Placement, Site, place
from stb_plus.scatter.probe import GroundProbe, Probe, nearest
from stb_plus.scatter.rules import RuleError, ScatterRule, ScatterSettings, settings_from

__all__ = [
    "ClassLookup",
    "GroundProbe",
    "Placement",
    "Probe",
    "RuleError",
    "ScatterRule",
    "ScatterSettings",
    "Site",
    "nearest",
    "place",
    "settings_from",
]
