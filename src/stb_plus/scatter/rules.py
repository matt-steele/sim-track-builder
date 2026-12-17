"""Scatter rules: what is placed, how densely, and where it may stand.

The rules live in the scatter pack's `pack.json` under `scatter`, beside the
textures they draw with, so a regional pack carries its own look and its own
placement (no tuning values in code). Reading treats the section as untrusted:
every field is checked and a bad one is named in the error.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

SECTION = "scatter"
"""Key of the rules in a pack manifest."""
SHAPES = ("rock", "shrub", "grass")
"""Procedural shapes a rule may use (see `stb_plus.scatter.shapes`)."""
MAX_DENSITY_PER_HA = 2000.0
"""Most instances per hectare a rule may ask for, so a typo cannot build millions."""
MAX_SEED = 2**32 - 1
"""Largest seed (the generator takes unsigned 32-bit words)."""


class RuleError(ValueError):
    """A scatter section is missing a field or has a value out of range."""


@dataclass(frozen=True)
class ScatterRule:
    """One kind of scatter and where it may stand.

    Attributes:
        kind: name of the kind, unique in the pack (also its kn5 group suffix).
        shape: procedural shape, one of SHAPES.
        texture: role of the pack texture it draws with.
        density_per_ha: candidates per hectare before the rules thin them.
        edge_m: (nearest, farthest) distance from the road edge, metres.
        max_slope_deg: steepest ground it stands on, degrees from level.
        classes: land-cover codes it grows on; empty means any.
        scale: (smallest, largest) uniform scale.
        radius_m: footprint radius at scale 1, metres.
        sink_m: how far it is pushed into the ground, metres.
        lod_out_m: distance it stops drawing at, metres.
        variants: how many shape variants are generated.
        chunk_m: centreline length merged into one mesh; None means the pack's. Keep it
            well under `lod_out_m`: a merged mesh stops drawing by the distance to its
            centre, so a long one would drop instances right beside the camera.

    """

    kind: str
    shape: str
    texture: str
    density_per_ha: float
    edge_m: tuple[float, float]
    max_slope_deg: float
    classes: frozenset[int]
    scale: tuple[float, float]
    radius_m: float
    sink_m: float
    lod_out_m: float
    variants: int
    chunk_m: float | None = None


@dataclass(frozen=True)
class ScatterSettings:
    """The whole scatter section: seed, chunking, clearance and the rules.

    Attributes:
        seed: base seed; the same seed and inputs give the same scatter.
        chunk_m: length of track (by centreline distance) merged into one mesh per kind,
            unless a rule sets its own.
        tile_m: side of the square tiles candidates are seeded by, metres.
        clearance_m: gap kept from any keep-out surface or wall, metres.
        rules: one rule per kind.

    """

    seed: int
    chunk_m: float
    tile_m: float
    clearance_m: float
    rules: tuple[ScatterRule, ...]


def settings_from(manifest: Mapping[str, Any]) -> ScatterSettings:
    """The scatter settings in a pack `manifest`. Raises RuleError if any field is bad."""
    section = manifest.get(SECTION)
    if not isinstance(section, Mapping):
        raise RuleError(f"the pack has no {SECTION!r} section")
    seed = _number(section, "seed", 0, MAX_SEED)
    if seed != int(seed):
        raise RuleError(f"seed {seed} is not a whole number")
    rules = tuple(_rule(entry) for entry in _list(section, "kinds"))
    kinds = [rule.kind for rule in rules]
    if not rules or len(set(kinds)) != len(kinds):
        raise RuleError(f"kinds must be one or more unique names, got {kinds}")
    return ScatterSettings(
        seed=int(seed),
        chunk_m=_number(section, "chunkM", 1.0, math.inf),
        tile_m=_number(section, "tileM", 1.0, math.inf),
        clearance_m=_number(section, "clearanceM", 0.0, math.inf),
        rules=rules,
    )


def _rule(entry: Any) -> ScatterRule:
    """One rule from its manifest entry."""
    if not isinstance(entry, Mapping):
        raise RuleError(f"a kind must be an object, got {entry!r}")
    shape = entry.get("shape")
    if shape not in SHAPES:
        raise RuleError(f"shape {shape!r} is not one of {SHAPES}")
    classes = _list(entry, "classes")
    if not all(isinstance(c, int) and 0 <= c <= 255 for c in classes):
        raise RuleError(f"classes must be land-cover codes 0 to 255, got {classes}")
    variants = _number(entry, "variants", 1, 64)
    chunk = _number(entry, "chunkM", 1.0, math.inf) if "chunkM" in entry else None
    return ScatterRule(
        kind=_text(entry, "kind"),
        shape=str(shape),
        texture=_text(entry, "texture"),
        density_per_ha=_number(entry, "densityPerHa", 0.0, MAX_DENSITY_PER_HA),
        edge_m=_pair(entry, "edgeM", 0.0),
        max_slope_deg=_number(entry, "maxSlopeDeg", 0.0, 90.0),
        classes=frozenset(classes),
        scale=_pair(entry, "scale", 1e-3),
        radius_m=_number(entry, "radiusM", 0.0, math.inf),
        sink_m=_number(entry, "sinkM", 0.0, math.inf),
        lod_out_m=_number(entry, "lodOutM", 0.0, math.inf),
        variants=int(variants),
        chunk_m=chunk,
    )


def _number(entry: Mapping[str, Any], key: str, low: float, high: float) -> float:
    """`entry[key]` as a finite number in [low, high]."""
    value = entry.get(key)
    if isinstance(value, bool) or not isinstance(value, int | float):
        raise RuleError(f"{key} must be a number, got {value!r}")
    if not (math.isfinite(value) and low <= value <= high):
        raise RuleError(f"{key} {value} is outside {low} to {high}")
    return float(value)


def _pair(entry: Mapping[str, Any], key: str, low: float) -> tuple[float, float]:
    """`entry[key]` as two finite numbers, at least `low`, the first not above the second."""
    value = entry.get(key)
    if not isinstance(value, list) or len(value) != 2:
        raise RuleError(f"{key} must be two numbers, got {value!r}")
    first = _number({key: value[0]}, key, low, math.inf)
    second = _number({key: value[1]}, key, low, math.inf)
    if first > second:
        raise RuleError(f"{key} {value} runs backwards")
    return (first, second)


def _text(entry: Mapping[str, Any], key: str) -> str:
    """`entry[key]` as a non-empty string."""
    value = entry.get(key)
    if not isinstance(value, str) or not value:
        raise RuleError(f"{key} must be a name, got {value!r}")
    return value


def _list(entry: Mapping[str, Any], key: str) -> list[Any]:
    """`entry[key]` as a list."""
    value = entry.get(key)
    if not isinstance(value, list):
        raise RuleError(f"{key} must be a list, got {value!r}")
    return value
