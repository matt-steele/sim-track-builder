"""Following the document's tree bands: each band's density and species mix.

The editor's tree bands (`scenery`) give a density per hectare and a mix of species
(`broadleaf`, `pine`, `cypress`, `shrub`). A rule whose models name a species
(`species` in the pack) follows them: it keeps its candidates at the band's density
times the share of the mix its species cover (times the rule's gain), and picks each
variant by the band's mix, so a pine band is mostly pines and a broadleaf band mostly
broadleaf trees, as the editor drew them.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

SPECIES = ("broadleaf", "pine", "cypress", "shrub")
"""Species a band's mix may name, and the columns of `BandMix.mix`."""


@dataclass(frozen=True)
class BandMix:
    """Each point's band: its density and species shares (zeros outside every band).

    Attributes:
        density_per_ha: (n,) density of the band the point stands in.
        mix: (n, len(SPECIES)) share of each species, in `SPECIES` order.

    """

    density_per_ha: np.ndarray
    mix: np.ndarray


MixLookup = Callable[[np.ndarray, np.ndarray], BandMix]
"""The band mix at each point, from the index of its nearest road edge point and its
distance from it (the arguments of `BandLookup`)."""


def species_columns(species: tuple[str, ...]) -> np.ndarray:
    """The `SPECIES` column of each model's species, (k,)."""
    return np.array([SPECIES.index(name) for name in species], dtype=np.int64)


def share_of(species: tuple[str, ...], mix: np.ndarray) -> np.ndarray:
    """The share (n,) of the band mix `mix` (n, 4) that a rule's species cover."""
    columns = sorted(set(species_columns(species).tolist()))
    return np.asarray(mix[:, columns].sum(axis=1))


def pick_variants(species: tuple[str, ...], mix: np.ndarray, draw: np.ndarray) -> np.ndarray:
    """The variant (n,) of each point, drawn by the band mix from `draw` in [0, 1).

    A variant's weight is its species' share in the mix, split between the variants of
    that species. A point whose mix covers none of the rule's species gets an even
    choice over all of them.
    """
    columns = species_columns(species)
    same = np.array([(columns == c).sum() for c in columns], dtype=np.float64)
    weights = mix[:, columns] / same
    total = weights.sum(axis=1, keepdims=True)
    even = np.full_like(weights, 1.0 / len(columns))
    chance = np.where(total > 0.0, weights / np.where(total > 0.0, total, 1.0), even)
    edges = np.cumsum(chance, axis=1)
    pick = (draw[:, None] >= edges).sum(axis=1)
    return np.asarray(np.minimum(pick, len(columns) - 1), dtype=np.int64)
