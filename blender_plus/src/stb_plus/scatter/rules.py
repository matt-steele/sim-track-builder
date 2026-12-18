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

import numpy as np

from stb_plus.scatter.bands import SPECIES
from stb_plus.scatter.landforms import LANDFORMS, Weights

SECTION = "scatter"
"""Key of the rules in a pack manifest."""
SHAPES = ("rock", "shrub", "grass", "model")
"""Shapes a rule may use: the procedural ones (`stb_plus.scatter.shapes`), or "model" for
the pack's own meshes (scanned rocks, foliage cards) named in the rule's `models`."""
MODEL_SHAPE = "model"
"""The shape whose variants are the pack's models."""
MAX_CLASS_WEIGHT = 10.0
"""Largest density weight a land-cover class may carry."""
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
        class_weights: (code, weight) pairs scaling the density on each land-cover class
            (shrubs thicker on shrubland, sparser on bare ground); a class not listed
            gets none. Empty means every allowed class at the plain density.
        scale: (smallest, largest) uniform scale.
        radius_m: footprint radius at scale 1, metres (for models, at least this; each
            model's own plan radius is used when larger, see `radii`).
        sink_m: how far it is pushed into the ground, metres.
        lod_out_m: distance it stops drawing at, metres.
        variants: how many shape variants are generated (for models, how many are named).
        chunk_m: centreline length merged into one mesh; None means the pack's. Keep it
            well under `lod_out_m`: a merged mesh stops drawing by the distance to its
            centre, so a long one would drop instances right beside the camera.
        models: names of the pack models used as variants, for the "model" shape.
        radii: footprint radius of each variant at scale 1, filled in from the models
            by the pack loader; empty means `radius_m` for every variant.
        in_bands: placed only inside the document's tree bands (the site's `in_band`),
            as the editor's trees are; nowhere when the site has no bands.
        species: the species of each model (one of `bands.SPECIES`); when given, the rule
            follows each band's density and species mix (`band_gain`) instead of its own
            density, which is then the most it may place per hectare (a band denser than
            that is clamped to it). A rule with species stands in the bands only, so it is
            `in_bands` whether or not it says `bands`.
        landform_weights: (landform, weight) pairs scaling the density where the
            terrain has that landform at full strength (`landforms`); empty leaves it.
        band_gain: factor on the band's density times its share of this rule's species
            (an understory thicker than the editor's thin shrub share has a gain over 1).
        far_lod_out_m: when beyond `lod_out_m`, far cards (`lods.far_card`) draw from
            `lod_out_m` out to this distance; 0 means none.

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
    class_weights: tuple[tuple[int, float], ...] = ()
    models: tuple[str, ...] = ()
    radii: tuple[float, ...] = ()
    in_bands: bool = False
    species: tuple[str, ...] = ()
    band_gain: float = 1.0
    landform_weights: Weights = ()
    far_lod_out_m: float = 0.0

    def weight_of(self, classes: np.ndarray) -> np.ndarray:
        """Density weight (n,) of each land-cover code in `classes`.

        Without class weights it is 1 on an allowed class (or any, when `classes` is
        empty) and 0 elsewhere.
        """
        if self.class_weights:
            table = dict(self.class_weights)
            return np.array([table.get(int(c), 0.0) for c in classes], dtype=np.float64)
        if not self.classes:
            return np.ones(len(classes))
        return np.isin(classes, sorted(self.classes)).astype(np.float64)

    def peak_weight(self) -> float:
        """The largest density weight of any class (1 without class weights)."""
        return max((w for _, w in self.class_weights), default=1.0)

    def radius_of(self, variant: np.ndarray) -> np.ndarray:
        """Footprint radius at scale 1 of each instance's `variant`."""
        if not self.radii:
            return np.full(len(variant), self.radius_m)
        return np.asarray(np.maximum(np.asarray(self.radii)[variant], self.radius_m))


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
    models = _models(entry) if shape == MODEL_SHAPE else ()
    variants = len(models) if models else _number(entry, "variants", 1, 64)
    chunk = _number(entry, "chunkM", 1.0, math.inf) if "chunkM" in entry else None
    if not isinstance(entry.get("bands", False), bool):
        raise RuleError(f"bands must be true or false, got {entry['bands']!r}")
    return ScatterRule(
        kind=_text(entry, "kind"),
        shape=str(shape),
        texture=_text(entry, "texture"),
        density_per_ha=_number(entry, "densityPerHa", 0.0, MAX_DENSITY_PER_HA),
        edge_m=_pair(entry, "edgeM", 0.0),
        max_slope_deg=_number(entry, "maxSlopeDeg", 0.0, 90.0),
        classes=frozenset(classes),
        scale=_pair(entry, "scale", 1e-3),
        radius_m=_number(entry, "radiusM", 0.0, math.inf) if "radiusM" in entry else 0.0,
        sink_m=_number(entry, "sinkM", 0.0, math.inf),
        lod_out_m=_number(entry, "lodOutM", 0.0, math.inf),
        variants=int(variants),
        chunk_m=chunk,
        class_weights=_weights(entry),
        models=models,
        in_bands=bool(entry.get("bands", False)) or "species" in entry,
        species=_species(entry, models),
        band_gain=_number(entry, "bandGain", 0.0, MAX_CLASS_WEIGHT) if "bandGain" in entry else 1.0,
        landform_weights=_landforms(entry),
        far_lod_out_m=_number(entry, "farLodOutM", 0.0, math.inf) if "farLodOutM" in entry else 0.0,
    )


def _species(entry: Mapping[str, Any], models: tuple[str, ...]) -> tuple[str, ...]:
    """The rule's optional `species`: one per model, each a band mix species."""
    if "species" not in entry:
        return ()
    names = _list(entry, "species")
    if len(names) != len(models) or not all(n in SPECIES for n in names):
        raise RuleError(f"species must name one of {SPECIES} for each model, got {names}")
    return tuple(names)


def _models(entry: Mapping[str, Any]) -> tuple[str, ...]:
    """The rule's model names: one or more, unique, for the "model" shape."""
    names = _list(entry, "models")
    if (
        not names
        or not all(isinstance(n, str) and n for n in names)
        or len(set(names)) != len(names)
    ):
        raise RuleError(f"models must be one or more unique names, got {names}")
    return tuple(names)


def _weights(entry: Mapping[str, Any]) -> tuple[tuple[int, float], ...]:
    """The rule's optional `classWeights`: land-cover code (as a string key) to weight."""
    table = entry.get("classWeights", {})
    if not isinstance(table, Mapping):
        raise RuleError(f"classWeights must be an object, got {table!r}")
    pairs = []
    for key, value in table.items():
        if not (isinstance(key, str) and key.isdigit() and int(key) <= 255):
            raise RuleError(f"classWeights keys must be land-cover codes 0 to 255, got {key!r}")
        name = f"classWeights {key}"
        pairs.append((int(key), _number({name: value}, name, 0.0, MAX_CLASS_WEIGHT)))
    return tuple(sorted(pairs))


def _landforms(entry: Mapping[str, Any]) -> Weights:
    """The rule's optional `landformWeights`: landform name to density weight."""
    table = entry.get("landformWeights", {})
    if not isinstance(table, Mapping):
        raise RuleError(f"landformWeights must be an object, got {table!r}")
    pairs = []
    for key, value in table.items():
        if key not in LANDFORMS:
            raise RuleError(f"landformWeights keys must be among {LANDFORMS}, got {key!r}")
        name = f"landformWeights {key}"
        pairs.append((str(key), _number({name: value}, name, 0.0, MAX_CLASS_WEIGHT)))
    return tuple(sorted(pairs))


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
