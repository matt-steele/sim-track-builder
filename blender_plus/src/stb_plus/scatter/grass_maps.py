"""Grass density, height and colour maps: what the `.stbg` runtime grows its blades from.

The kn5 draws grass as placed clumps; a runtime that grows blades itself wants maps
instead (`vegetation.grass` in the manifest, STBG-FR-4). They come from the same grass
rules and the same site as the clumps, so the two agree on where grass grows and how
thick it is: density is the rules' own weights (distance band, land cover, landforms)
as a share of the thickest grass rule, height is the rule's scale as a share of the tallest, and
the colour tints from dry where the land is poor for grass to lush where it is best.
The grid is the road's bounding box when a build has no terrain; the `.stbg` handoff
passes the terrain's own as `MapGrid` (STBG-10), so the maps share its samples.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.scatter.nearest_points import nearest
from stb_plus.scatter.place import Site, rule_weight
from stb_plus.scatter.rules import MODEL_SHAPE, ScatterRule, ScatterSettings

GRASS_SHAPE = "grass"
"""The procedural rule shape whose rules feed the maps."""
GRASS_TEXTURE = "grass"
"""The texture role that marks a rule as grass whatever its shape (a pack's grass clump models)."""
CELL_M = 2.0
"""Side of a map cell, metres, unless the area would need too many cells."""
MAX_CELLS = 1 << 20
"""Most cells a map may have (a 1024 x 1024 grid); the cell grows to fit."""
DRY_RGB = (112, 116, 62)
"""Tint where grass is poorest (weight near 0): a dry olive, close to the ground's colour so the
blades blend into it rather than stand out as straw."""
LUSH_RGB = (78, 118, 48)
"""Tint where grass is best (weight at the rule's peak): green."""
FULL = 255
"""Largest 8-bit sample."""
KEEPOUT_STEPS = (-0.5, 0.0, 0.5)
"""Where a cell is probed for keep-out surfaces, as shares of its side from its centre: its
corners, edge middles and centre, so no blade grown anywhere in the cell stands on the road."""


@dataclass(frozen=True)
class MapGrid:
    """A regular grid of cell centres on the plan.

    Attributes:
        origin: (x, z) of the first cell's centre, kn5 frame, metres.
        cell_m: side of a cell.
        columns: cells along x.
        rows: cells along z.

    """

    origin: tuple[float, float]
    cell_m: float
    columns: int
    rows: int

    def centres(self) -> np.ndarray:
        """(rows * columns, 2) cell centres as x, z, row by row."""
        xs = self.origin[0] + np.arange(self.columns) * self.cell_m
        zs = self.origin[1] + np.arange(self.rows) * self.cell_m
        grid_x, grid_z = np.meshgrid(xs, zs)
        return np.asarray(np.c_[grid_x.ravel(), grid_z.ravel()])


@dataclass(frozen=True)
class GrassMaps:
    """The three maps on one grid.

    Attributes:
        grid: where the cells are.
        density: (rows, columns) float32, 0 to 1: how thick the grass grows.
        height: (rows, columns) float32, 0 to 1: blade height as a share of the tallest rule's.
        colour: (rows, columns, 3) uint8: tint, dry to lush.

    """

    grid: MapGrid
    density: np.ndarray
    height: np.ndarray
    colour: np.ndarray


def grid_for(edges: np.ndarray, reach_m: float) -> MapGrid:
    """The grid covering road edge points `edges` (m, 2) and `reach_m` beyond them.

    The cell is `CELL_M` unless that needs more than `MAX_CELLS` cells; then it grows.
    """
    low, high = edges.min(axis=0) - reach_m, edges.max(axis=0) + reach_m
    span = np.maximum(high - low, CELL_M)
    cell = max(CELL_M, float(np.sqrt(span[0] * span[1] / MAX_CELLS)))
    columns, rows = (int(np.ceil(extent / cell)) + 1 for extent in span)
    return MapGrid((float(low[0]), float(low[1])), cell, columns, rows)


def grass_rules(settings: ScatterSettings) -> list[ScatterRule]:
    """The rules that grow grass, in rule order.

    A rule grows grass when it uses the procedural grass shape, or when it places pack
    models drawn with the grass texture: a regional pack's grass is clump models, and the
    runtime should grow blades where those clumps grow.
    """
    return [
        rule
        for rule in settings.rules
        if rule.shape == GRASS_SHAPE
        or (rule.shape == MODEL_SHAPE and rule.texture == GRASS_TEXTURE)
    ]


def build_grass_maps(
    settings: ScatterSettings,
    site: Site,
    density_scale: float = 1.0,
    grid: MapGrid | None = None,
) -> GrassMaps | None:
    """The grass maps of `settings`' grass rules on `site`; None when it has no grass rule.

    `density_scale` is the preset's share of the density (the clumps are thinned the same
    way); `grid` is the terrain's grid, or None for the road's bounding box.
    """
    rules = grass_rules(settings)
    if not rules or not len(site.edges):
        return None
    # Step 1: the grid, and each cell's distance from the road edge.
    grid = grid or grid_for(site.edges, max(rule.edge_m[1] for rule in rules))
    centres = grid.centres()
    distance, nearest_edge = nearest(centres, site.edges)
    clear = clear_of_keepout(site, centres, grid.cell_m)
    # Step 2: each rule's thickness, height and tint per cell, summed by thickness.
    thickest = max(rule.density_per_ha for rule in rules)
    tallest = max(sum(rule.scale) / 2.0 for rule in rules)
    thick = np.zeros(len(centres))
    tall = np.zeros(len(centres))
    tint = np.zeros((len(centres), 3))
    for rule in rules:
        weight = rule_weight(rule, site, centres[:, 0], centres[:, 1])
        share = weight * _window(rule, site, distance, nearest_edge) * clear
        part = share * rule.density_per_ha / thickest * density_scale
        thick += part
        tall += part * (sum(rule.scale) / 2.0 / tallest)
        lush = np.clip(weight / rule.peak_weight(), 0.0, 1.0)[:, None]
        tint += part[:, None] * (np.array(DRY_RGB) * (1 - lush) + np.array(LUSH_RGB) * lush)
    # Step 3: the means over the rules, and 8-bit colour; bare cells take the dry tint.
    covered = thick > 0
    height = np.where(covered, tall / np.where(covered, thick, 1.0), 0.0)
    colour = np.where(covered[:, None], tint / np.where(covered, thick, 1.0)[:, None], DRY_RGB)
    shape = (grid.rows, grid.columns)
    return GrassMaps(
        grid,
        np.clip(thick, 0.0, 1.0).astype(np.float32).reshape(shape),
        height.astype(np.float32).reshape(shape),
        np.clip(np.rint(colour), 0, FULL).astype(np.uint8).reshape(*shape, 3),
    )


def clear_of_keepout(site: Site, centres: np.ndarray, cell_m: float) -> np.ndarray:
    """1 for each cell of side `cell_m` around `centres` with no keep-out surface in it, else 0.

    The runtime grows blades anywhere in a cell, so one road, kerb or run-off sample in the
    cell clears it; the placed clumps still reach the road edge.
    """
    clear = np.ones(len(centres))
    for dx in KEEPOUT_STEPS:
        for dz in KEEPOUT_STEPS:
            hit = site.keepout.probe(centres[:, 0] + dx * cell_m, centres[:, 1] + dz * cell_m).hit
            clear[hit] = 0.0
    return clear


def _window(
    rule: ScatterRule, site: Site, distance: np.ndarray, nearest_edge: np.ndarray
) -> np.ndarray:
    """1 where a cell is in the rule's distance band (and in a tree band, if asked)."""
    inside = (distance >= rule.edge_m[0]) & (distance <= rule.edge_m[1])
    if rule.in_bands:
        # why: placement keeps band rules to the document's bands, nowhere without them.
        inside &= site.in_band(nearest_edge, distance) if site.in_band else False
    return inside.astype(np.float64)
