"""Placing scatter by rules on the built ground, the same way every time.

Candidates come from square tiles on the plan. Each tile has its own random
generator, seeded by the pack seed, the kind and the tile's position, so a tile
always yields the same candidates whatever else changes, and an edit near one
part of the track leaves the rest of the scatter where it was. Each candidate is
then kept only where every rule allows it: its distance from the road edge, the
land cover, the slope of the ground under it, ground under its whole footprint,
no keep-out surface (road, kerb, run-off, gravel, sand, pit) under any of it,
and room from every wall. It stands at the lowest ground under its footprint, so
nothing floats on a slope. Its chunk is the centreline chunk of the nearest road edge point.
"""

from __future__ import annotations

import math
import zlib
from collections.abc import Callable
from dataclasses import dataclass

import numpy as np

from stb_plus.scatter.bands import BandMix, MixLookup, pick_variants, share_of
from stb_plus.scatter.landforms import LandformLookup, landform_factor, peak_factor
from stb_plus.scatter.nearest_points import nearest
from stb_plus.scatter.probe import GroundProbe
from stb_plus.scatter.rules import ScatterRule, ScatterSettings

SQUARE_M_PER_HA = 10_000.0
"""Square metres in a hectare."""
FOOTPRINT_POINTS = 6
"""Fewest points probed round each candidate's footprint, besides its centre."""
FOOTPRINT_SPACING_M = 1.5
"""Widest gap between probed points round a footprint, metres: under the 4 m service
road, so no keep-out strip slips between two points of a big tree's ring."""
FOOTPRINT_RINGS = (1.0, 0.5)
"""Rings probed round each candidate, as shares of its footprint radius: the outer
ring finds a strip crossing the footprint, the inner one a strip ending inside it."""
DRAWS = 6
"""Random numbers drawn per tile cell: jitter x, jitter z, keep, yaw, scale, variant."""
CANDIDATE_COLUMNS = 6
"""Columns of a candidate: x, z, yaw, scale and variant draws, keep share."""
SEED_OFFSET = 1 << 31
"""Added to tile numbers so they seed the generator as unsigned words."""

ClassLookup = Callable[[np.ndarray, np.ndarray], np.ndarray]
"""Land-cover class codes (uint8) at kn5-frame x and z arrays."""
BandLookup = Callable[[np.ndarray, np.ndarray], np.ndarray]
"""Whether each point lies in a tree band (bool), from the index of its nearest road edge
point in `Site.edges` and its distance from it, metres."""


@dataclass(frozen=True)
class Site:
    """Everything placement reads about the built track, in the kn5 frame.

    Attributes:
        ground: the meshes scatter may stand on.
        keepout: the surfaces nothing may stand on or overhang.
        edges: (m, 2) road edge points as plan x, z.
        edge_s: (m,) centreline distance of each edge point, metres.
        walls: (k, 2) points along every wall, as plan x, z.
        classes_at: land cover at x, z; None when there is none (every class allowed).
        landforms_at: each landform's 0..1 strength at x, z (`landforms`); None when the
            terrain has no working grid (every rule at its plain density).
        in_band: the document's tree bands, for rules placed in bands only; None when
            the track has none.
        band_mix: each band's density and species mix, for rules that follow them; None
            when the track has no bands.

    """

    ground: GroundProbe
    keepout: GroundProbe
    edges: np.ndarray
    edge_s: np.ndarray
    walls: np.ndarray
    classes_at: ClassLookup | None = None
    in_band: BandLookup | None = None
    band_mix: MixLookup | None = None
    landforms_at: LandformLookup | None = None


@dataclass(frozen=True)
class Placement:
    """The instances of one kind: where they stand, how they turn and their chunk.

    Attributes:
        rule: the rule they were placed by.
        positions: (n, 3) base points in the kn5 frame.
        yaw: (n,) turn about +y, radians.
        scale: (n,) uniform scale.
        variant: (n,) which shape variant.
        chunk: (n,) centreline chunk number.

    """

    rule: ScatterRule
    positions: np.ndarray
    yaw: np.ndarray
    scale: np.ndarray
    variant: np.ndarray
    chunk: np.ndarray


def place(settings: ScatterSettings, site: Site, density_scale: float = 1.0) -> list[Placement]:
    """The placed instances of every rule of `settings` on `site`.

    `density_scale` (above 0, at most 1) keeps that share of each rule's placements, the
    same ones every time: a preset's scatter density.
    """
    return [place_rule(rule, settings, site, density_scale) for rule in settings.rules]


def place_rule(
    rule: ScatterRule, settings: ScatterSettings, site: Site, density_scale: float = 1.0
) -> Placement:
    """The placed instances of one rule, thinned to `density_scale` of its density."""
    # Step 1: candidates from every tile near the road, and the cheap rules first.
    boost = _boost(rule, site)
    draws = candidates(rule, settings, site.edges, boost)
    distance, nearest_edge = nearest(draws[:, 0:2], site.edges)
    keep = (distance >= rule.edge_m[0]) & (distance <= rule.edge_m[1])
    if rule.in_bands:
        # why: band trees stand where the editor's trees stood, and nowhere without bands.
        keep &= site.in_band(nearest_edge, distance) if site.in_band else False
    # why: candidates were drawn at the densest class and landform's rate; thin each to its own.
    # why: the preset's density thins the same candidates, so Low is a subset of High.
    keep &= draws[:, 5] < rule_weight(rule, site, draws[:, 0], draws[:, 1]) * density_scale / boost
    mix = site.band_mix(nearest_edge, distance) if rule.species and site.band_mix else None
    if mix is not None:
        # why: a rule that follows the bands thins to each band's density and mix.
        keep &= _follows_bands(rule, mix, draws[:, 5], density_scale)
    draws, nearest_edge = draws[keep], nearest_edge[keep]
    # Step 2: the ground rules, probed on the built meshes, each variant's own footprint.
    scale = rule.scale[0] + draws[:, 3] * (rule.scale[1] - rule.scale[0])
    variant = np.minimum((draws[:, 4] * rule.variants).astype(np.int64), rule.variants - 1)
    if mix is not None:
        variant = pick_variants(rule.species, mix.mix[keep], draws[:, 4])
    reach = rule.radius_of(variant) * scale + settings.clearance_m
    base, ok = footprint(site, draws[:, 0:2], reach, rule.max_slope_deg)
    # why: walls are vertical, so no probe meets them; keep the footprint off them by plan
    # distance, measured only for the few candidates still standing.
    wall_gap, _ = nearest(draws[ok, 0:2], site.walls)
    ok[np.flatnonzero(ok)] = wall_gap >= reach[ok]
    # Step 3: what is left, standing at its lowest ground, pushed in by its sink.
    positions = np.c_[draws[:, 0], base - rule.sink_m * scale, draws[:, 1]][ok]
    chunk_m = rule.chunk_m or settings.chunk_m
    chunk = np.floor(site.edge_s[nearest_edge[ok]] / chunk_m).astype(np.int64)
    return Placement(rule, positions, draws[ok, 2] * 2.0 * np.pi, scale[ok], variant[ok], chunk)


def _boost(rule: ScatterRule, site: Site) -> float:
    """How far over its plain density `rule` can go on `site`: densest class times landforms."""
    classed = site.classes_at is not None and bool(rule.classes or rule.class_weights)
    shaped = site.landforms_at is not None
    return (rule.peak_weight() if classed else 1.0) * (
        peak_factor(rule.landform_weights) if shaped else 1.0
    )


def rule_weight(rule: ScatterRule, site: Site, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """(n,) density weight of `rule` at kn5 points (x, z): its class's times its landforms'."""
    weight = np.ones(len(x))
    if site.classes_at is not None and (rule.classes or rule.class_weights):
        weight *= rule.weight_of(site.classes_at(x, z))
    if site.landforms_at is not None and rule.landform_weights:
        weight *= landform_factor(rule.landform_weights, site.landforms_at(x, z), len(x))
    return weight


def _follows_bands(
    rule: ScatterRule, mix: BandMix, share: np.ndarray, density_scale: float = 1.0
) -> np.ndarray:
    """Whether each candidate (with keep share `share`) survives its band's thinning.

    The band's density times the share of its mix the rule's species cover, times the
    rule's gain, as a fraction of the density the candidates were drawn at. A band denser
    than the rule's ceiling is clamped to it: no candidates exist beyond that density.
    `density_scale` is the preset's share of that density.
    """
    wanted = mix.density_per_ha * share_of(rule.species, mix.mix) * rule.band_gain * density_scale
    return np.asarray(share < wanted / rule.density_per_ha)


def footprint(
    site: Site, points: np.ndarray, reach: np.ndarray, max_slope_deg: float
) -> tuple[np.ndarray, np.ndarray]:
    """(lowest ground height, allowed) for each point (n, 2) with its footprint radius.

    Allowed means: ground under the centre no steeper than `max_slope_deg`, ground
    under every footprint point, and no keep-out surface under any of them.
    """
    # Step 1: the centre plus rings of points no farther apart than the spacing on
    # the widest footprint.
    widest = float(reach.max()) if len(reach) else 0.0
    count = max(FOOTPRINT_POINTS, math.ceil(2.0 * np.pi * widest / FOOTPRINT_SPACING_M))
    turns = np.linspace(0.0, 2.0 * np.pi, count, endpoint=False)
    ring = np.stack([np.cos(turns), np.sin(turns)], axis=1)
    offsets = np.concatenate([np.zeros((1, 2)), *(ring * share for share in FOOTPRINT_RINGS)])
    probes = points[:, None, :] + offsets[None, :, :] * reach[:, None, None]
    x, z = probes[:, :, 0].ravel(), probes[:, :, 1].ravel()
    # Step 2: ground everywhere, level enough at the centre, keep-out nowhere.
    ground = site.ground.probe(x, z)
    shape = (len(points), len(offsets))
    blocked = site.keepout.probe(x, z).hit.reshape(shape).any(axis=1)
    heights = ground.height.reshape(shape)
    min_up = np.cos(np.radians(max_slope_deg))
    level = ground.up.reshape(shape)[:, 0] >= min_up - 1e-12
    allowed = np.isfinite(heights).all(axis=1) & level & ~blocked
    lowest = np.where(np.isfinite(heights), heights, np.inf).min(axis=1)
    base = np.where(allowed, lowest, 0.0)
    return base, allowed


def candidates(
    rule: ScatterRule, settings: ScatterSettings, edges: np.ndarray, boost: float = 1.0
) -> np.ndarray:
    """(n, 6) candidates near the road: x, z, yaw, scale, variant and keep-share draws.

    The draws are in [0, 1). Each tile within reach of the road edge is a jittered grid
    of cells; a cell's candidate is kept with the chance that gives the rule's density times `boost`
    exactly. The keep share is where its keep draw fell within that chance, so keeping
    only shares under w / boost leaves the density times w, with the same candidates.
    """
    density = rule.density_per_ha * boost
    if density <= 0.0 or not len(edges):
        return np.zeros((0, CANDIDATE_COLUMNS))
    # Step 1: tiles over the edges' extent grown by the rule's reach, near the road only.
    tile = settings.tile_m
    reach = rule.edge_m[1] + tile
    low = np.floor((edges.min(axis=0) - reach) / tile).astype(np.int64)
    high = np.floor((edges.max(axis=0) + reach) / tile).astype(np.int64)
    ix, iz = np.meshgrid(np.arange(low[0], high[0] + 1), np.arange(low[1], high[1] + 1))
    tiles = np.c_[ix.ravel(), iz.ravel()]
    gap, _ = nearest((tiles + 0.5) * tile, edges)
    tiles = tiles[gap <= rule.edge_m[1] + tile * np.sqrt(0.5)]
    # Step 2: the cell grid every tile shares, and each tile's own draws.
    per_side = max(1, int(np.ceil(tile * np.sqrt(density / SQUARE_M_PER_HA))))
    cell = tile / per_side
    chance = density / SQUARE_M_PER_HA * cell * cell
    gx, gz = np.meshgrid(np.arange(per_side), np.arange(per_side))
    grid = np.c_[gx.ravel(), gz.ravel()].astype(np.float64)
    kind = zlib.crc32(rule.kind.encode("utf-8"))
    found = []
    for tx, tz in tiles:
        rng = np.random.default_rng(
            [settings.seed, kind, int(tx) + SEED_OFFSET, int(tz) + SEED_OFFSET]
        )
        draw = rng.random((len(grid), DRAWS))
        xz = (np.array([tx, tz]) * per_side + grid + draw[:, 0:2]) * cell
        found.append(np.c_[xz, draw[:, 3:6], draw[:, 2] / chance][draw[:, 2] < chance])
    return np.concatenate(found) if found else np.zeros((0, CANDIDATE_COLUMNS))
