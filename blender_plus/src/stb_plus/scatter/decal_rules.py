"""Decal rules: what the pack scatters flat on the ground round the stamped objects.

The rules live in the scatter pack's `pack.json` under `scatter.decals`, beside the one
atlas texture (and its normal map) every decal is cut from. A decal is a small draped
quad with a cut-out picture (pebbles, twigs, flakes, dry tufts) that sits where an
object's ground stamp leaves debris, so the ground has real relief close to the road
instead of a flat texture. Reading treats the section as untrusted: every field is
checked and a bad one is named in the error.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

from stb_plus.scatter.rules import MAX_SEED, RuleError, _list, _number, _pair

SECTION = "decals"
"""Key of the decal rules inside the pack's `scatter` section."""
MAX_SEGMENTS = 4
"""Most quads along a side of one decal (a decal drapes over the ground in a grid of them)."""
MAX_PER_CELL = 20.0
"""Most decals a rule may ask for per footprint cell, so a typo cannot build millions."""
MAX_COUNT = 1_000_000
"""Largest cap on decals in one build."""
MAX_GRID = 16
"""Most atlas cells along a side."""


@dataclass(frozen=True)
class DecalKind:
    """One rule: which stamped objects it dresses and what it scatters round them.

    Attributes:
        stamp: the stamp kind (`rock`, `shrub`, `built`, ...) whose footprints it follows.
        cells: atlas cells it draws from, numbered row by row from the top left.
        per_cell: expected decals per footprint cell (before the preset's density).
        reach_m: how far from a footprint cell a decal may lie, metres.
        size_m: (smallest, largest) side of a decal, metres.

    """

    stamp: str
    cells: tuple[int, ...]
    per_cell: float
    reach_m: float
    size_m: tuple[float, float]


@dataclass(frozen=True)
class DecalSettings:
    """The whole decal section.

    Attributes:
        texture: role of the atlas texture (its look names the shader and normal map).
        grid: (columns, rows) of the atlas.
        seed: base seed; the same seed and inputs give the same decals.
        chunk_m: side of the square plan areas decals are merged into, metres.
        lod_out_m: distance they stop drawing at, metres (a preset's own distance wins).
        cell_m: side of a footprint cell, metres.
        lift_m: height above the ground a decal lies at, so it never z-fights it.
        max_slope_deg: steepest ground a decal lies on, degrees from level.
        segments: quads along each side of a decal.
        inset: share of an atlas cell left as gutter at each side (against mip bleed).
        max_count: most decals in a build (a deterministic share is kept beyond it).
        kinds: the rules.

    """

    texture: str
    grid: tuple[int, int]
    seed: int
    chunk_m: float
    lod_out_m: float
    cell_m: float
    lift_m: float
    max_slope_deg: float
    segments: int
    inset: float
    max_count: int
    kinds: tuple[DecalKind, ...]


def decals_from(manifest: Mapping[str, Any]) -> DecalSettings | None:
    """The decal settings in a pack `manifest`; None when the pack has none.

    Raises RuleError if a field is bad.
    """
    section = manifest.get("scatter", {}).get(SECTION)
    if section is None:
        return None
    if not isinstance(section, Mapping):
        raise RuleError(f"{SECTION} must be an object, got {section!r}")
    texture = section.get("texture")
    if not isinstance(texture, str):
        raise RuleError(f"{SECTION}: texture must name a pack texture role, got {texture!r}")
    grid = (_whole(section, "columns", MAX_GRID), _whole(section, "rows", MAX_GRID))
    kinds = tuple(_kind(entry, grid[0] * grid[1]) for entry in _list(section, "kinds"))
    stamps = [kind.stamp for kind in kinds]
    if not kinds or len(set(stamps)) != len(stamps):
        raise RuleError(f"{SECTION}: kinds must be one or more unique stamps, got {stamps}")
    return DecalSettings(
        texture=texture,
        grid=grid,
        seed=_whole(section, "seed", MAX_SEED),
        chunk_m=_number(section, "chunkM", 1.0, math.inf),
        lod_out_m=_number(section, "lodOutM", 0.0, math.inf),
        cell_m=_number(section, "cellM", 0.05, math.inf),
        lift_m=_number(section, "liftM", 0.0, 1.0),
        max_slope_deg=_number(section, "maxSlopeDeg", 0.0, 90.0),
        segments=_whole(section, "segments", MAX_SEGMENTS, low=1),
        inset=_number(section, "inset", 0.0, 0.49),
        max_count=_whole(section, "maxCount", MAX_COUNT, low=1),
        kinds=kinds,
    )


def _kind(entry: Any, cells: int) -> DecalKind:
    """One rule from its manifest entry; `cells` is how many the atlas has."""
    if not isinstance(entry, Mapping) or not isinstance(entry.get("stamp"), str):
        raise RuleError(f"a decal kind must be an object naming its stamp, got {entry!r}")
    picked = _list(entry, "cells")
    if not picked or not all(
        isinstance(c, int) and not isinstance(c, bool) and 0 <= c < cells for c in picked
    ):
        raise RuleError(f"{entry['stamp']}: cells must be atlas cells 0 to {cells - 1}")
    return DecalKind(
        stamp=entry["stamp"],
        cells=tuple(picked),
        per_cell=_number(entry, "perCell", 0.0, MAX_PER_CELL),
        reach_m=_number(entry, "reachM", 0.0, math.inf),
        size_m=_pair(entry, "sizeM", 0.01),
    )


def _whole(entry: Mapping[str, Any], key: str, high: float, low: float = 0) -> int:
    """`entry[key]` as a whole number in [low, high]."""
    value = _number(entry, key, low, high)
    if value != int(value):
        raise RuleError(f"{key} {value} is not a whole number")
    return int(value)
