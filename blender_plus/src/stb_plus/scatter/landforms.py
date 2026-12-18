"""Density by landform: how a rule thins or thickens in washes, crests, cliffs and scree.

A rule's optional `landformWeights` give its density factor where a landform is at
full strength: grass with `"wash": 0.2` leaves the wash beds nearly bare, rocks with
`"wash": 1.8` gather in them. Each landform's strength at a point is 0..1 (the
terrain's working-grid masks, handed over as a lookup on the site), and its factor
there runs from 1 at strength 0 to the weight at strength 1; the factors multiply.
A site without the lookup (no terrain, or erosion off) leaves every rule at its
plain density.
"""

from __future__ import annotations

from collections.abc import Callable, Mapping

import numpy as np

LANDFORMS = ("wash", "crest", "hollow", "steep", "cliff", "scree")
"""The landforms a rule may weight, as the terrain's working-grid masks name them."""

LandformLookup = Callable[[np.ndarray, np.ndarray], Mapping[str, np.ndarray]]
"""Each landform's 0..1 strength at kn5 points (x, z), by name."""
Weights = tuple[tuple[str, float], ...]
"""(landform, density factor at full strength) pairs of one rule."""


def landform_factor(weights: Weights, found: Mapping[str, np.ndarray], count: int) -> np.ndarray:
    """(count,) density factor of `weights` where the landforms have `found` strengths.

    A landform missing from `found` counts as absent (factor 1).
    """
    factor = np.ones(count)
    for name, weight in weights:
        if name in found:
            factor *= 1.0 + np.clip(found[name], 0.0, 1.0) * (weight - 1.0)
    return factor


def peak_factor(weights: Weights) -> float:
    """The largest factor `weights` can give anywhere: every thickening landform at full."""
    return float(np.prod([max(weight, 1.0) for _, weight in weights]))
