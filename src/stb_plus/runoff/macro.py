"""The macro colour of run-off: one factor per texel and channel that the scanned detail multiplies.

`ksPerPixelMultiMap_NMDetail` multiplies its detail by the diffuse where the
diffuse's alpha is 0 (docs/DECISIONS.md, the road atlas), so the macro texture
carries the per-track look over a tiling CC0 scan: patchy brightness and a slight
warm-cool shift at two scales (no visible repeats), a disturbed band at the road's
edge, dust far from it, and ruts or rubber streaks running along the road
(TRACKSIDE.md, section 6: macro variation and wear where cars go). Every value is a
function of the world position and the road, so charts and meshes meet seamlessly.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.runoff.charts import GAP_TILES, Chart, ChartAtlas
from stb_plus.runoff.field import TrackEdges, bilinear, edge_field
from stb_plus.runoff.noise import fbm, value_noise
from stb_plus.runoff.paint import Paint, band_cover, painted, stripe_colour
from stb_plus.runoff.style import MacroStyle

CHANNELS = 4
"""RGBA: colour factors, and alpha 0 so the detail multiplies everywhere."""
MAX_BYTE = 255
"""Largest 8-bit channel value (factor 1)."""
PATCH_OCTAVES = 4
"""Octaves of the small patch noise."""
BROAD_OCTAVES = 3
"""Octaves of the broad patch noise (four times larger)."""
BROAD_SCALE = 4.0
"""Size of the broad patches, in small patches."""
BROAD_WEIGHT = 0.4
"""Share of the broad patches in the brightness noise."""
HUE_SCALE = 3.0
"""Size of the warm-cool patches, in small patches."""
EDGE_JITTER = 0.5
"""How far, as a share of the band, noise moves the disturbed band's inner limit."""
STREAK_SOFTNESS = 0.08
"""Noise range over which a streak fades in at its border."""
STREAK_FADE_M = 30.0
"""Length of the patches along the road where streaks come and go."""
COARSE_M = 0.5
"""Grid spacing of the ground colour (its finest noise octave is about 0.9 m)."""
SEEDS = {"patch": 0, "broad": 10, "hue": 20, "streak": 40, "fade": 50}
"""Seed offset of each noise, added to the surface's own seed."""


def chart_rect(atlas: ChartAtlas, chart: Chart) -> tuple[int, int, int, int]:
    """Texel rows and columns (row0, row1, col0, col1) of a chart plus half the gap round it."""
    pad = GAP_TILES * atlas.tile_m / 2.0
    scale = atlas.px / atlas.span_m
    col0 = max(int(np.floor((chart.u0_m - pad) * scale)), 0)
    col1 = min(int(np.ceil((chart.u0_m + chart.width_m + pad) * scale)), atlas.px)
    row0 = max(int(np.floor((chart.v0_m - pad) * scale)), 0)
    row1 = min(int(np.ceil((chart.v0_m + chart.depth_m + pad) * scale)), atlas.px)
    return row0, row1, col0, col1


@dataclass(frozen=True)
class MacroJob:
    """What a surface's macro is painted from: its style, the road's edges and its seed.

    `paint`, when set, lays a painted band behind the kerbs over the ground colour.
    """

    style: MacroStyle
    edges: TrackEdges
    seed: int
    paint: Paint | None = None


def macro_image(atlas: ChartAtlas, job: MacroJob) -> np.ndarray:
    """The macro texture (px, px, 4) uint8, top row first, for every chart of `atlas`.

    Texels outside every chart hold the style's mean level.
    """
    image = np.zeros((atlas.px, atlas.px, CHANNELS), dtype=np.uint8)
    image[:, :, :3] = round(job.style.level * MAX_BYTE)
    for chart in atlas.charts:
        row0, row1, col0, col1 = chart_rect(atlas, chart)
        image[row0:row1, col0:col1, :3] = chart_pixels(atlas, chart, job)
    return image


def chart_pixels(atlas: ChartAtlas, chart: Chart, job: MacroJob) -> np.ndarray:
    """The macro colour bytes (rows, columns, 3) of one chart's texel rectangle."""
    # Step 1: each texel centre back to the world: atlas metres minus the chart's offset.
    row0, row1, col0, col1 = chart_rect(atlas, chart)
    metres = atlas.metres_per_texel
    x = (np.arange(col0, col1) + 0.5) * metres - chart.u0_m + chart.x0
    z = (np.arange(row0, row1) + 0.5) * metres - chart.v0_m + chart.z0
    box = (float(x[0]), float(z[0]), float(x[-1] - x[0]), float(z[-1] - z[0]))
    field = edge_field(job.edges, box)
    # Step 2: the slowly varying ground colour on a coarse grid, read back per texel.
    cx = np.arange(box[0], box[0] + box[2] + 2 * COARSE_M, COARSE_M)
    cz = np.arange(box[1], box[1] + box[3] + 2 * COARSE_M, COARSE_M)
    cgx, cgz = np.meshgrid(cx, cz)
    ground = ground_colour(job.style, (cgx, cgz), field.sample(cgx, cgz)[0], job.seed)
    gx, gz = np.meshgrid((x - cx[0]) / COARSE_M, (z - cz[0]) / COARSE_M)
    rgb = np.stack([bilinear(ground[:, :, c], gx, gz) for c in range(3)], axis=-1)
    # Step 3: the paint and the streaks need every texel: their edges are a few texels wide.
    wx, wz = np.meshgrid(x, z)
    if job.paint is not None:
        rgb = paint_layer(rgb, (wx, wz), box, job)
    distance, along = field.sample(wx, wz)
    rgb *= streak_factor(job.style, distance, along, job.seed)[..., None]
    return np.asarray(np.round(np.clip(rgb, 0.0, 1.0) * MAX_BYTE), dtype=np.uint8)


def paint_layer(
    rgb: np.ndarray,
    world: tuple[np.ndarray, np.ndarray],
    box: tuple[float, float, float, float],
    job: MacroJob,
) -> np.ndarray:
    """Colour factors `rgb` (rows, columns, 3) at texels `world` with the job's paint band.

    `box` (x0, z0, width, depth) bounds the texels; the kerbs' distance field covers it.
    """
    assert job.paint is not None  # why: only called for a job with paint
    kerbs = edge_field(job.paint.kerbs, box)
    distance, _ = kerbs.sample(*world)
    cover = band_cover(job.paint.band, distance, world, job.seed)
    colour = stripe_colour(job.paint, distance)
    return painted(rgb, cover, colour, job.style.level)


def ground_colour(
    style: MacroStyle, world: tuple[np.ndarray, np.ndarray], distance: np.ndarray, seed: int
) -> np.ndarray:
    """Colour factors (..., 3) at world points (x, z) `distance` from the road, before streaks."""
    x, z = world
    # Step 1: patchy brightness at two scales and a warm-cool shift.
    patch = style.patch_m
    small = fbm(x / patch, z / patch, seed + SEEDS["patch"], PATCH_OCTAVES)
    broad = BROAD_SCALE * patch
    large = fbm(x / broad, z / broad, seed + SEEDS["broad"], BROAD_OCTAVES)
    noise = (1.0 - BROAD_WEIGHT) * small + BROAD_WEIGHT * large
    hue_m = HUE_SCALE * patch
    hue = style.hue * fbm(x / hue_m, z / hue_m, seed + SEEDS["hue"], BROAD_OCTAVES)
    shade = style.level * (1.0 + style.variation * noise)
    rgb = np.stack([shade * (1.0 + hue), shade, shade * (1.0 - hue)], axis=-1)
    rgb *= np.asarray(style.tint)
    # Step 2: the disturbed band at the road edge, then the dust beyond it.
    rgb *= _band(style, distance, small)[..., None]
    return np.asarray(rgb * _dust(style, distance, large))


def streak_factor(
    style: MacroStyle, distance: np.ndarray, along: np.ndarray, seed: int
) -> np.ndarray:
    """Brightness factor of the streaks at road (distance, s): 1 off them, `shade` on them."""
    streaks = style.streaks
    # Noise long along the road and narrow across it: elongated marks parallel to it.
    marks = value_noise(
        along / streaks.length_m, distance / streaks.width_m, seed + SEEDS["streak"]
    )
    cover = streaks.cover * np.exp(-distance / streaks.reach_m)
    on = np.clip((marks - (1.0 - cover)) / STREAK_SOFTNESS, 0.0, 1.0)
    # Streaks come and go along the lap, as where cars actually ran wide.
    comes = value_noise(along / STREAK_FADE_M, np.zeros_like(along), seed + SEEDS["fade"])
    return np.asarray(1.0 - (1.0 - streaks.shade) * on * comes)


def _band(style: MacroStyle, distance: np.ndarray, noise: np.ndarray) -> np.ndarray:
    """Factor of the disturbed band: `edge_shade` at the road edge, 1 past `edge_m` (jittered)."""
    limit = style.edge_m * (1.0 + EDGE_JITTER * noise)
    t = np.clip(distance / np.maximum(limit, 1e-6), 0.0, 1.0)
    inside = 1.0 - t * t * (3.0 - 2.0 * t)
    return np.asarray(1.0 - (1.0 - style.edge_shade) * inside)


def _dust(style: MacroStyle, distance: np.ndarray, noise: np.ndarray) -> np.ndarray:
    """RGB factors (..., 3) of the dust that settles from `edge_m` out over `dust_m`."""
    t = np.clip((distance - style.edge_m) / style.dust_m, 0.0, 1.0)
    amount = t * (1.0 - 0.5 * (noise + 1.0) * 0.5)
    dust = np.asarray(style.dust)
    return np.asarray(1.0 + (dust - 1.0) * amount[..., None])
