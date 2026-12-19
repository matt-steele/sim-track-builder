"""Where decals lie: round the footprints of each stamped object kind, on open ground.

Footprints (plan points where an object meets the ground) are counted on a coarse grid;
each footprint cell draws a Poisson number of decals (the rule's `per_cell`, scaled by
the preset's density) that land within the rule's reach of it, uniformly over the disc.
Decals that would lie on no ground, on ground too steep, or on a keep-out surface (the
road) are dropped, and a build over `max_count` keeps an even random share.
"""

from __future__ import annotations

import math
from collections.abc import Mapping
from dataclasses import dataclass

import numpy as np

from stb_plus.scatter import DecalKind, DecalSettings, GroundProbe, Site

TWO_PI = 2.0 * math.pi
"""A full turn, radians."""


@dataclass(frozen=True)
class DecalPlacement:
    """The decals of a build, one row each.

    Attributes:
        positions: (n, 2) centres as plan x, z in the kn5 frame.
        size: (n,) side of each decal, metres.
        yaw: (n,) turn about +y, radians.
        cell: (n,) atlas cell each draws.
        stamp: (n,) index into the settings' kinds of the rule that placed it.

    """

    positions: np.ndarray
    size: np.ndarray
    yaw: np.ndarray
    cell: np.ndarray
    stamp: np.ndarray

    def __len__(self) -> int:
        """How many decals there are."""
        return len(self.size)

    def take(self, keep: np.ndarray) -> DecalPlacement:
        """The decals chosen by `keep` (a boolean mask or an index array), in order."""
        return DecalPlacement(*(column[keep] for column in self._columns()))

    def _columns(self) -> tuple[np.ndarray, ...]:
        """Every column, in field order."""
        return (self.positions, self.size, self.yaw, self.cell, self.stamp)


def empty_placement() -> DecalPlacement:
    """A placement with no decals."""
    return DecalPlacement(
        np.zeros((0, 2)), np.zeros(0), np.zeros(0), np.zeros(0, np.int64), np.zeros(0, np.int64)
    )


def footprint_cells(points: np.ndarray, cell_m: float) -> np.ndarray:
    """Centres (k, 2) of the distinct `cell_m` cells holding any of the plan `points`, sorted."""
    if not len(points):
        return np.zeros((0, 2))
    cells = np.unique(np.floor(np.asarray(points) / cell_m).astype(np.int64), axis=0)
    return np.asarray((cells + 0.5) * cell_m)


def kind_decals(
    ruled: tuple[int, DecalKind], centres: np.ndarray, density: float, rng: np.random.Generator
) -> DecalPlacement:
    """The candidate decals of one (index, rule) over its footprint `centres`, unfiltered."""
    index, kind = ruled
    # Step 1: how many decals each footprint cell draws, and where each lands round it.
    counts = rng.poisson(kind.per_cell * density, len(centres))
    owner = np.repeat(np.arange(len(centres)), counts)
    total = len(owner)
    radius = kind.reach_m * np.sqrt(rng.random(total))
    angle = rng.random(total) * TWO_PI
    offset = np.stack([np.cos(angle), np.sin(angle)], axis=1) * radius[:, None]
    # Step 2: each one's size, turn and atlas cell.
    return DecalPlacement(
        centres[owner] + offset,
        rng.uniform(kind.size_m[0], kind.size_m[1], total),
        rng.random(total) * TWO_PI,
        rng.choice(np.asarray(kind.cells, dtype=np.int64), total),
        np.full(total, index, dtype=np.int64),
    )


def on_open_ground(
    placement: DecalPlacement, ground: GroundProbe, keepout: GroundProbe, max_slope_deg: float
) -> np.ndarray:
    """(n,) True for decals whose centre is on level enough ground clear of keep-out surfaces."""
    x, z = placement.positions[:, 0], placement.positions[:, 1]
    probed = ground.probe(x, z)
    with np.errstate(invalid="ignore"):
        level = probed.up >= math.cos(math.radians(max_slope_deg))
    return np.asarray(probed.hit & level & ~keepout.probe(x, z).hit)


def place_decals(
    settings: DecalSettings,
    footprints: Mapping[str, np.ndarray],
    site: Site,
    density_scale: float = 1.0,
) -> DecalPlacement:
    """Every decal of `settings` round `footprints` (stamp kind to plan points) on `site`.

    `density_scale` is the share of each rule's decals kept (a preset's density).
    """
    # Step 1: each rule's candidates over its stamp kind's footprint cells.
    found = [empty_placement()]
    for index, kind in enumerate(settings.kinds):
        points = footprints.get(kind.stamp)
        if points is None:
            continue
        centres = footprint_cells(points, settings.cell_m)
        rng = np.random.default_rng([settings.seed, index])
        found.append(kind_decals((index, kind), centres, density_scale, rng))
    merged = DecalPlacement(
        *(np.concatenate(column) for column in zip(*(f._columns() for f in found), strict=True))
    )
    # Step 2: only those on open, level ground.
    placed = merged.take(on_open_ground(merged, site.ground, site.keepout, settings.max_slope_deg))
    # Step 3: an even random share when over the cap.
    if len(placed) > settings.max_count:
        rng = np.random.default_rng([settings.seed, len(settings.kinds)])
        keep = np.sort(rng.choice(len(placed), settings.max_count, replace=False))
        placed = placed.take(keep)
    return placed
