"""The CSP track config (`extension/ext_config.ini`) for a polished package.

Custom Shaders Patch reads `extension/ext_config.ini` from a track's folder; vanilla
AC1 and Formula Libre ignore the folder, so the base package works without it
(FR-15). The config only names materials and sets switches: grass on grass
materials (GRASS_FX), how each material takes rain (RAIN_FX), and a sky that
reaches below the horizon on tracks with a big height range (WEATHER_FX).
"""

from __future__ import annotations

import re
from collections.abc import Iterable, Mapping, Sequence

import numpy as np

from stb_plus.core import Kn5, TrackPackage
from stb_plus.csp.ini_text import IniSection, format_ini
from stb_plus.csp.roles import (
    ASPHALT,
    GRASS,
    KERB,
    LINES,
    LOOSE,
    PAVED,
    WALL,
    material_roles,
    surface_keys,
)

EXT_CONFIG = "extension/ext_config.ini"
"""Where CSP looks for a track's own config, relative to the track folder."""
ENCODING = "ascii"
"""Text encoding of the config; every name in it passes `SAFE_MATERIAL`."""
HEADER = (
    "Custom Shaders Patch track config, written by Track Polish.",
    "Vanilla AC1 and Formula Libre ignore the extension folder.",
)
"""Comment lines at the top of the file."""
SAFE_MATERIAL = re.compile(r"^[A-Za-z0-9_.-]+$")
"""Material names CSP's lists can hold as written; others (with commas, spaces or
the filter characters `?{}!&|`) are left out rather than escaped."""
LIST_SEPARATOR = ", "
"""Between names in a CSP material list."""
GRASS_FX, RAIN_FX, WEATHER_FX = "GRASS_FX", "RAIN_FX", "WEATHER_FX"
"""Config sections this module writes."""
ROLE_LISTS: tuple[tuple[str, str, tuple[str, ...]], ...] = (
    (GRASS_FX, "GRASS_MATERIALS", (GRASS,)),
    (GRASS_FX, "OCCLUDING_MATERIALS", (ASPHALT, PAVED, KERB, LINES)),
    (GRASS_FX, "OCCLUDING_MATERIALS_ALPHA", (LOOSE,)),
    (RAIN_FX, "PUDDLES_MATERIALS", (ASPHALT, PAVED)),
    (RAIN_FX, "SOAKING_MATERIALS", (ASPHALT, PAVED)),
    (RAIN_FX, "SMOOTH_MATERIALS", (KERB, WALL)),
    (RAIN_FX, "ROUGH_MATERIALS", (GRASS, LOOSE)),
    (RAIN_FX, "LINES_MATERIALS", (LINES,)),
)
"""(section, key, roles): each CSP material list and the roles that fill it, from
the CSP track docs (Grass FX, RainFX). Grass grows on grass and stops at hard
surfaces, fading out on sand and gravel; puddles form on tarmac; kerbs and walls
stay smooth; grass and loose ground get no reflections; paint lines turn slick."""
SECTION_NEEDS = {GRASS_FX: "GRASS_MATERIALS"}
"""A section is written only when this key of it has materials; a section not
listed here is written when any of its keys has some."""
GRASS_FX_SETTINGS = (
    ("MASK_MAIN_THRESHOLD", "-1"),
    ("MASK_RED_THRESHOLD", "0"),
    ("MASK_MIN_LUMINANCE", "-1"),
    ("MASK_MAX_LUMINANCE", "1"),
)
"""Grass on every texel of a grass material (the docs' spawn-everywhere mask): the
editor's grass materials cover only grass, so no colour mask is needed."""
SKY_RELIEF_M = 50.0
"""Height range (metres) from which the sky is drawn below the horizon too."""
SKY_BELOW_HORIZON = (("SKY_BELOW_HORIZON", "1"),)
"""CSP's full-sphere sky, so looking down from a ridge never shows the sky's edge."""


def relief_m(kn5s: Iterable[Kn5]) -> float:
    """Height range in metres (highest minus lowest world Y) of every mesh vertex."""
    # Step 1: each mesh's lowest and highest point in the kn5 frame (Y up).
    low, high = np.inf, -np.inf
    for kn5 in kn5s:
        for node, world in kn5.root.walk():
            if node.mesh is None or len(node.mesh.positions) == 0:
                continue
            local = node.mesh.positions.astype(np.float64)
            heights = (np.c_[local, np.ones(len(local))] @ world)[:, 1]
            low, high = min(low, float(heights.min())), max(high, float(heights.max()))
    # Step 2: no meshes at all is no relief.
    return high - low if high >= low else 0.0


def config_sections(roles: Mapping[str, str], relief: float) -> list[IniSection]:
    """The config's sections for materials with `roles` on a track `relief` metres high.

    Material lists are sorted by name, so the same package always gives the same text.
    """
    # Step 1: each material list from the roles; unsafe names are left out.
    lists: dict[str, list[tuple[str, str]]] = {GRASS_FX: [], RAIN_FX: []}
    for section, key, wanted in ROLE_LISTS:
        names = [m for m, r in roles.items() if r in wanted and SAFE_MATERIAL.match(m)]
        if names:
            lists[section].append((key, LIST_SEPARATOR.join(sorted(names))))
    # Step 2: keep the sections that have what they need, then the fixed settings.
    sections = []
    for name, values in lists.items():
        needed = SECTION_NEEDS.get(name)
        if values and (needed is None or any(k == needed for k, _ in values)):
            extra = GRASS_FX_SETTINGS if name == GRASS_FX else ()
            sections.append(IniSection(name, (*values, *extra)))
    if relief >= SKY_RELIEF_M:
        sections.append(IniSection(WEATHER_FX, SKY_BELOW_HORIZON))
    return sections


def ext_config(package: TrackPackage, kn5s: Sequence[Kn5], aliases: Mapping[str, str]) -> str:
    """The text of `extension/ext_config.ini` for `package` drawn with `kn5s`.

    `kn5s` are the models as they will be written (the polished ones), and `aliases`
    maps a prefix of the caller's own visual mesh names to a class (for example the
    polished road's chunks to `ROAD`), see `stb_plus.csp.roles.mesh_class`.
    """
    roles = material_roles(kn5s, surface_keys(package), aliases)
    return format_ini(config_sections(roles, relief_m(kn5s)), HEADER)


def csp_files(
    package: TrackPackage, kn5s: Sequence[Kn5], aliases: Mapping[str, str]
) -> dict[str, bytes]:
    """The CSP files to add to the package, by path: today only `EXT_CONFIG`.

    Arguments as for `ext_config`.
    """
    return {EXT_CONFIG: ext_config(package, kn5s, aliases).encode(ENCODING)}
