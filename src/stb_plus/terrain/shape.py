"""The editor's parametric land (relief, points, curves): the next-best height source.

A packet without a heightmap still says what its land is made of: `terrain.relief`
(rolling hills from a few numbers), `terrain.points` (round hills and hollows) and
`terrain.curves` (ridges, embankments and valleys along a line). The editor's ground
is a plane plus the sum of those, so the same sum carries the land on beyond the
editor's ground when there is no heightmap, and beyond the heightmap when there is
no open data:

- a point's bump is its height at the point, easing to nothing at its radius;
- a curve's bump is the height along its line, held across its flat top, easing to
  nothing over its falloff width;
- the relief is octaves of noise from `featureM` down, each `roughness` as tall as
  the one before, `heightM` high in all.

The relief's hills are this module's own noise, not the editor's: they continue the
land in the editor's style and size, not hill for hill (lower fidelity, reported).
The join to the real ground at the border is the height model's work (`heights`).
"""

from __future__ import annotations

import itertools
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from typing import Any

import numpy as np

from stb_plus.terrain.field import GridField
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import value_noise

SHAPE_SPACING_M = 10.0
"""Node spacing of the shape's height field, metres (the editor's heightmap spacing)."""
MIN_FEATURE_M = 20.0
"""Finest relief octave, metres: two nodes of the field."""
NODES_PER_OCTAVE = 2.0
"""Fewest field nodes per wavelength an octave needs to be kept (the Nyquist limit)."""
FAR_FEATURE_M = 250.0
"""Finest relief octave kept far out, where the terrain's vertices are 100 m apart.

A relief whose `featureM` is already under this still keeps its first octave far out
(`relief_octaves` always gives one), so its hills carry on, sampled coarsely."""
MAX_FIELD_NODES = 4_000_000
"""Most nodes of a shape's height field; a longer track gets wider node spacing."""
DEFAULT_FALLOFF_M = 60.0
"""A curve's falloff width when the document gives none, metres."""
MAX_OCTAVES = 8
"""Most relief octaves, whatever the feature size."""
NEAR_SOURCES = ("heightmap", "relief, points and curves", "border heights")
"""Names of the near height sources, best first, for the report."""
FAR_SOURCES = ("open data", "relief, points and curves", "flat")
"""Names of the far height sources, best first, for the report."""


@dataclass(frozen=True)
class Ridge:
    """A terrain curve: a line of heights with a flat top and a falloff.

    Attributes:
        points: (n, 3) kn5 x, height in metres, kn5 z of each point along the line.
        top_width_m: width of the flat top, metres.
        falloff_m: distance over which the bump eases to nothing beside the top, metres.

    """

    points: np.ndarray = field(repr=False)
    top_width_m: float = 0.0
    falloff_m: float = DEFAULT_FALLOFF_M


@dataclass(frozen=True)
class TerrainShape:
    """The document's parametric land.

    Attributes:
        relief: (heightM, featureM, roughness, seed), or None without relief.
        hills: (n, 4) kn5 x, kn5 z, height and radius of each terrain point, metres.
        ridges: the terrain curves.

    """

    relief: tuple[float, float, float, int] | None = None
    hills: np.ndarray = field(default_factory=lambda: np.zeros((0, 4)), repr=False)
    ridges: tuple[Ridge, ...] = ()

    @property
    def empty(self) -> bool:
        """Whether nothing here shapes the land (no hills, ridges or relief height)."""
        flat = self.relief is None or self.relief[0] <= 0.0 or self.relief[1] <= 0.0
        return flat and len(self.hills) == 0 and not self.ridges


def terrain_shape(terrain: Mapping[str, Any] | None) -> TerrainShape | None:
    """The shape in a document's `terrain` object; None when it shapes nothing.

    Points and curves holding a number that is not finite are left out.
    """
    if not terrain:
        return None
    relief = terrain.get("relief")
    numbers = None
    if relief:
        numbers = (
            float(relief.get("heightM", 0.0)),
            float(relief.get("featureM", 0.0)),
            # why: each octave is `roughness` as tall as the last; outside 0..1 the
            # octaves grow without end or their weights sum to nothing.
            float(np.clip(relief.get("roughness", 0.5), 0.0, 1.0)),
            int(relief.get("seed", 0)),
        )
        # why: a relief with a number that is not finite would make every height NaN.
        if not np.isfinite(numbers[:3]).all():
            numbers = None
    hills = [[p["x"], p["z"], p["heightM"], p["radiusM"]] for p in terrain.get("points", [])]
    # why: one height that is not a number would spread through every sum (untrusted input).
    hills = [hill for hill in hills if np.isfinite(hill).all()]
    ridges = tuple(
        Ridge(
            np.array([[p["x"], p["heightM"], p["z"]] for p in curve["points"]], dtype=np.float64),
            float(curve.get("topWidthM", 0.0)),
            float(curve.get("falloffM", DEFAULT_FALLOFF_M)),
        )
        for curve in terrain.get("curves", [])
        if curve.get("points")
    )
    ridges = tuple(ridge for ridge in ridges if np.isfinite(ridge.points).all())
    # why: bumps are summed in a fixed order, so the same items give the same heights
    # to the last bit whatever order the document or the scene lists them in.
    table = np.array(sorted(hills), dtype=np.float64).reshape(-1, 4)
    shape = TerrainShape(numbers, table, tuple(sorted(ridges, key=ridge_key)))
    return None if shape.empty else shape


def ridge_key(ridge: Ridge) -> tuple[float, ...]:
    """A sort key that orders ridges by their numbers alone."""
    return (*ridge.points.ravel().tolist(), ridge.top_width_m, ridge.falloff_m)


def falloff(t: np.ndarray) -> np.ndarray:
    """1 at `t` = 0 easing with flat ends to 0 at `t` >= 1: a bump's cross profile."""
    return np.asarray(1.0 - smoothstep(t))


def hill_heights(hills: np.ndarray, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """Sum of the terrain points' bumps at kn5 points (x, z), metres."""
    total = np.zeros(np.shape(x))
    for hx, hz, height, radius in hills:
        total += height * falloff(np.hypot(x - hx, z - hz) / max(radius, 1e-9))
    return total


def ridge_heights(ridge: Ridge, x: np.ndarray, z: np.ndarray) -> np.ndarray:
    """One curve's bump at kn5 points (x, z): its nearest height times its cross profile."""
    line = ridge.points
    if len(line) == 1:
        line = np.vstack([line, line])
    nearest = np.full(np.shape(x), np.inf)
    height = np.zeros(np.shape(x))
    for a, b in itertools.pairwise(line):
        edge = np.array([b[0] - a[0], b[2] - a[2]])
        along = ((x - a[0]) * edge[0] + (z - a[2]) * edge[1]) / max(float(edge @ edge), 1e-12)
        t = np.clip(along, 0.0, 1.0)
        distance = np.hypot(x - a[0] - t * edge[0], z - a[2] - t * edge[1])
        closer = distance < nearest
        nearest = np.where(closer, distance, nearest)
        height = np.where(closer, a[1] + t * (b[1] - a[1]), height)
    beside = np.maximum(nearest - ridge.top_width_m / 2.0, 0.0)
    return np.asarray(height * falloff(beside / max(ridge.falloff_m, 1e-9)))


def relief_octaves(feature_m: float, finest_m: float) -> list[float]:
    """Relief wavelengths from `feature_m`, halving, down to `finest_m` (at least one)."""
    out = [feature_m]
    while out[-1] / 2.0 >= finest_m and len(out) < MAX_OCTAVES:
        out.append(out[-1] / 2.0)
    return out


def relief_heights(
    relief: tuple[float, float, float, int], axes: tuple[np.ndarray, np.ndarray], finest_m: float
) -> np.ndarray:
    """(len(zs), len(xs)) relief heights on the plan grid of `axes` (xs, zs), metres.

    Octaves from the feature size down to `finest_m`, each `roughness` as tall as the
    one before, scaled so all together reach `heightM` at most.
    """
    height_m, feature_m, roughness, seed = relief
    xs, zs = axes
    total, weight, weights = np.zeros((len(zs), len(xs))), 1.0, 0.0
    for octave, wavelength in enumerate(relief_octaves(feature_m, finest_m)):
        total += weight * value_noise(xs, zs, wavelength, seed * MAX_OCTAVES + octave)
        weights += weight
        weight *= roughness
    return np.asarray(height_m * total / weights)


def shape_field(shape: TerrainShape, xz: np.ndarray, finest_m: float = MIN_FEATURE_M) -> GridField:
    """The shape's heights as a field covering kn5 points `xz` (n, 2), above its plane.

    `finest_m` is the finest relief octave kept (`FAR_FEATURE_M` far out). Nodes are
    `SHAPE_SPACING_M` apart, or wider when the points span so far that the field would
    pass `MAX_FIELD_NODES`; then octaves under `NODES_PER_OCTAVE` nodes are left out too,
    since the nodes cannot carry them (they would alias into false bumps).
    """
    spacing = field_spacing(xz)
    finest_m = max(finest_m, NODES_PER_OCTAVE * spacing)
    low = np.floor(xz.min(axis=0) / spacing) * spacing - spacing
    high = xz.max(axis=0) + 2.0 * spacing
    xs = np.arange(low[0], high[0], spacing)
    # why: fields run south to north (plan north is -z), so rows go from the largest z down.
    norths = np.arange(-high[1], -low[1] + spacing, spacing)
    zs = -norths
    x, z = np.meshgrid(xs, zs)
    values = hill_heights(shape.hills, x, z)
    for ridge in shape.ridges:
        values += ridge_heights(ridge, x, z)
    if shape.relief is not None and shape.relief[0] > 0.0 and shape.relief[1] > 0.0:
        values += relief_heights(shape.relief, (xs, zs), finest_m)
    return GridField((float(xs[0]), float(norths[0])), spacing, values)


def field_spacing(xz: np.ndarray) -> float:
    """Node spacing of the height field covering `xz`: the finest within `MAX_FIELD_NODES`."""
    span = np.ptp(xz, axis=0) + 4.0 * SHAPE_SPACING_M
    return float(max(SHAPE_SPACING_M, np.sqrt(span[0] * span[1] / MAX_FIELD_NODES)))


def chosen_heights(
    fields: Sequence[GridField | None], shape: TerrainShape | None, xz: np.ndarray
) -> tuple[GridField | None, GridField | None, tuple[str, str]]:
    """(near, far, their names): the best height sources present, for vertices `xz`.

    `fields` is (the document's heightmap, the open data's heights), either None.
    Near: the heightmap, else the shape, else none (the border's heights carry on).
    Far: the open data, else the shape without its fine relief, else none (flat).
    """
    heightmap, open_data = fields
    near, far = heightmap, open_data
    near_name = NEAR_SOURCES[0] if heightmap is not None else NEAR_SOURCES[2]
    far_name = FAR_SOURCES[0] if open_data is not None else FAR_SOURCES[2]
    if shape is not None and len(xz):
        if near is None:
            near, near_name = shape_field(shape, xz), NEAR_SOURCES[1]
        if far is None:
            far, far_name = shape_field(shape, xz, FAR_FEATURE_M), FAR_SOURCES[1]
    return near, far, (near_name, far_name)
