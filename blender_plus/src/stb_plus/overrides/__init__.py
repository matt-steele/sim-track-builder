"""Hand edits that survive a rebuild: overrides keyed by the kn5 node they replace.

Public entry point of the `overrides` category; no Blender dependency (TP-FR-37). A
person edits a copy of a Game mesh in the protected collection; the Blender side reads
it as an `Override` (the whole replacement mesh), keeps it across rebuilds, and the
build applies it to the freshly composed kn5 models (`apply_overrides`) before they
are realised in Game, so the edit reaches the kn5. Physics meshes are never overridden
(hard rule 3).
"""

from stb_plus.overrides.apply import AppliedOverrides, apply_overrides, element_of, overridden_nodes
from stb_plus.overrides.records import Override, OverrideKey, override_from_arrays

__all__ = [
    "AppliedOverrides",
    "Override",
    "OverrideKey",
    "apply_overrides",
    "element_of",
    "overridden_nodes",
    "override_from_arrays",
]
