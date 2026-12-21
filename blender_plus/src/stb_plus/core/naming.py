"""AC1 node-name rules: which meshes are physics, which surface they use, which are markers.

From sim-track-builder's `claude_log/archive/AC1_FORMAT_NOTES.md`: a collision mesh is named
`<digits><SURFACE KEY><anything>` and is physical only when the digits are above 0;
`AC_*` names are gameplay dummies (grid slots, pit boxes, timing gates).
"""

from __future__ import annotations

import re
from dataclasses import dataclass

BUILTIN_SURFACES = ("ROAD", "GRASS", "KERB", "SAND", "WALL", "PIT")
"""Surface keys AC1 knows without a `surfaces.ini` section."""
MARKER_PREFIX = "AC_"
"""Prefix of every gameplay dummy and its marker mesh."""
ROLE_PHYSICS, ROLE_VISUAL, ROLE_MARKER = "physics", "visual", "marker"
"""Mesh roles, as written in the intermediate document."""

_LEADING_DIGITS = re.compile(r"^(\d+)(.*)$")
_MARKERS = (
    (re.compile(r"^AC_START_(\d+)$"), "start"),
    (re.compile(r"^AC_PIT_(\d+)$"), "pit"),
    (re.compile(r"^AC_HOTLAP_START_(\d+)$"), "hotlap"),
    (re.compile(r"^AC_TIME_(\d+)_([LR])$"), "time"),
    (re.compile(r"^AC_AB_START_([LR])$"), "ab-start"),
    (re.compile(r"^AC_AB_FINISH_([LR])$"), "ab-finish"),
)


@dataclass(frozen=True)
class MeshName:
    """What a mesh's name says about it."""

    role: str
    physics_id: int | None
    surface: str | None


@dataclass(frozen=True)
class MarkerName:
    """What a dummy's name says about it."""

    kind: str
    index: int | None
    side: str | None


def classify_mesh(name: str, surface_keys: tuple[str, ...]) -> MeshName:
    """Classifies a mesh by its node name.

    `surface_keys` are the keys known for the track (its `surfaces.ini` plus the
    built-ins). The longest key that starts the name after its digits wins, so
    `RUNOFF` is not read as `R...`.
    """
    # Markers first: their names carry digits too, but never a surface.
    if name.startswith(MARKER_PREFIX):
        return MeshName(ROLE_MARKER, None, None)
    match = _LEADING_DIGITS.match(name)
    if match is None:
        return MeshName(ROLE_VISUAL, None, None)
    # The leading number is the physics id; 0 means graphics only.
    physics_id, rest = int(match.group(1)), match.group(2)
    keys = sorted((k for k in surface_keys if rest.startswith(k)), key=len, reverse=True)
    surface = keys[0] if keys else None
    role = ROLE_PHYSICS if physics_id > 0 and surface is not None else ROLE_VISUAL
    return MeshName(role, physics_id, surface)


def classify_marker(name: str) -> MarkerName:
    """Classifies an `AC_*` dummy; unknown dummies get kind `other`."""
    # Try each known pattern; groups are an index and/or a side letter.
    for pattern, kind in _MARKERS:
        match = pattern.match(name)
        if match is None:
            continue
        index = next((int(g) for g in match.groups() if g.isdigit()), None)
        side = next((g for g in match.groups() if g in ("L", "R")), None)
        return MarkerName(kind, index, side)
    return MarkerName("other", None, None)
