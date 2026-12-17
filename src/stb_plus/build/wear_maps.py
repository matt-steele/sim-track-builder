"""The road's wear maps: colour, macro normal and specular maps over the road atlas.

`road_wear` lays the racing line on the road (`wear_track`), places the lap's one-off
features (`wear_features`), then fills each chunk's strip of the atlas texel by texel
from the continuous layers (`wear_layers`) and the features (`wear_paint`). Three
images come out, each `WEAR_PX` square in the atlas's UV layout (first row is v = 0):

- colour: a multiplier for the CC0 asphalt, stored as `NEUTRAL` x multiplier, so wear
  can lighten (dust, old patches) as well as darken (rubber, sealant, marks);
- normal: tangent-space normals (x along u, across the road; y along v, along it) from
  a height field of undulations, ruts, sealant ridges and patch steps;
- maps: specular, gloss and reflection for the stock shader's `txMaps`.

With `markings`, the painted lines are drawn and worn (`wear_lines`); the colour then
carries an alpha that says where paint draws instead of the asphalt.

Strips are filled `MARGIN_PX` texels beyond their edges (the road place clamped), so
filtering and mips never pull in the empty atlas between strips.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build import wear_layers as layers
from stb_plus.build.markings import Markings
from stb_plus.build.road import RoadGrid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, Strip, chunk_extents
from stb_plus.build.wear_features import Features, wear_features
from stb_plus.build.wear_lines import paint_stripes, paint_texels, paint_wear, with_paint
from stb_plus.build.wear_loads import Drive, as_drive
from stb_plus.build.wear_noise import NoiseSpec, fbm
from stb_plus.build.wear_paint import Block, paint_cracks, paint_marks, paint_patches, paint_seams
from stb_plus.build.wear_track import WearTrack, wear_track
from stb_plus.core import AiLine

WEAR_PX = ATLAS_PX * 2
"""Most texels along each side of the wear maps (Cholla r2: 6 cm per wear texel)."""
MIN_WEAR_PX = 256
"""Fewest texels along each side of the wear maps."""
FINEST_TEXEL_M = 0.03
"""Wear texels are never finer than this: a small road gets a smaller image."""
MARGIN_PX = 8
"""Texels each strip is filled beyond its edges."""
NEUTRAL = 0.8
"""Colour value (0 to 1) that leaves the asphalt as it is; the material's lighting is
divided by it, so a neutral texel draws exactly as the unworn road did."""
DARKENING = {"rubber": 0.45, "marks": 0.6, "marbles": 0.4, "joint": 0.15, "crack": 0.65}
"""How much each layer darkens the asphalt at full strength."""
SEALANT_TONE = 0.3
"""Colour multiplier of crack sealant (near-black bitumen)."""
DUST_RGB = (1.2, 1.1, 0.95)
"""Colour multiplier of the grit at the edges (warm, light: desert dust)."""
DUST_STRENGTH = 0.5
"""How far dust pulls the colour towards `DUST_RGB` at full strength."""
MAPS_BASE = (0.75, 0.6, 0.0)
"""Specular, gloss and reflection of the plain asphalt."""
MAPS_GAIN = {
    "rubber": (0.2, 0.25),
    "sealant": (0.25, 0.4),
    "dust": (-0.45, -0.4),
    "painted": (0.1, 0.25),
}
"""What each layer adds to specular and gloss at full strength."""
HEIGHT_M = {
    "undulation": 0.004,
    "rut": 0.002,
    "sealant": 0.0015,
    "patch": -0.0015,
    "crack": -0.002,
    "painted": 0.0015,
}
"""Height each layer gives the surface at full strength, metres."""
UNDULATION = NoiseSpec(2.5, 131, octaves=3)
"""The long, low waves every paved road has."""
NORMAL_GAIN = 6.0
"""Exaggeration of the macro slopes, so millimetre relief reads in low sun."""
FLAT_NORMAL = (128, 128, 255)
"""A normal map texel pointing straight out of the surface."""


@dataclass(frozen=True)
class WearMaps:
    """The three wear images, each uint8 (WEAR_PX, WEAR_PX, 3), first row v = 0.

    `alpha` (uint8, WEAR_PX square) goes with the colour: 0 where the asphalt shows,
    up to `wear_lines.PAINT_ALPHA` where paint draws.
    """

    colour: np.ndarray
    normal: np.ndarray
    maps: np.ndarray
    alpha: np.ndarray


def wear_side(span_m: float) -> int:
    """Texels along each side of the wear maps for an atlas of side `span_m` metres.

    The power of two whose texels come closest to, but not finer than, `FINEST_TEXEL_M`,
    kept between `MIN_WEAR_PX` and `WEAR_PX`.
    """
    side = MIN_WEAR_PX
    while side < WEAR_PX and span_m / (side * 2) >= FINEST_TEXEL_M:
        side *= 2
    return side


def road_wear(
    grid: RoadGrid,
    atlas: RoadAtlas,
    drive: AiLine | Drive | None,
    markings: Markings | None = None,
) -> WearMaps:
    """The wear maps of the conformed `grid` laid out by `atlas`, driven as `drive` says.

    `drive` is the racing line, or a `Drive` that adds a measured g-load field (without
    one the loads are estimated from the line). `markings` are the painted lines
    (`road_markings`); None paints none.
    """
    # Step 1: the line and loads per row, and the lap's features.
    drive = as_drive(drive)
    track = wear_track(grid, drive.line, drive.loads)
    features = wear_features(track)
    # Step 2: blank maps: neutral colour, flat normals, plain asphalt.
    side = wear_side(atlas.span_m)
    colour = np.full((side, side, 3), round(NEUTRAL * 255), dtype=np.uint8)
    normal = np.full((side, side, 3), FLAT_NORMAL, dtype=np.uint8)
    maps = np.full((side, side, 3), _bytes(np.array(MAPS_BASE)), dtype=np.uint8)
    alpha = np.zeros((side, side), dtype=np.uint8)
    # Step 3: each strip's texels, filled from its block of road places.
    blank = Markings((), (), 0.0)
    for strip, (_, _, start) in zip(atlas.strips, chunk_extents(grid), strict=True):
        rows, cols, block = strip_block(strip, start, track, (atlas.span_m, side))
        (c, a), n, m = paint_block(block, track, features, markings or blank)
        colour[rows, cols], alpha[rows, cols] = c, a
        normal[rows, cols], maps[rows, cols] = n, m
    return WearMaps(colour, normal, maps, alpha)


def strip_block(
    strip: Strip, start: float, track: WearTrack, image: tuple[float, int]
) -> tuple[slice, slice, Block]:
    """The texel rows and columns of `strip` (plus margin) and their road places.

    `image` is the atlas side in metres and the wear image's side in texels.
    """
    # Step 1: the strip's texels, grown by the margin and kept inside the image.
    span_m, side = image
    texel_m = span_m / side
    r0 = max(0, int(strip.y0 / texel_m) - MARGIN_PX)
    r1 = min(side, int(np.ceil((strip.y0 + strip.length_m) / texel_m)) + MARGIN_PX)
    c0 = max(0, int(strip.x0 / texel_m) - MARGIN_PX)
    c1 = min(side, int(np.ceil((strip.x0 + strip.width_m) / texel_m)) + MARGIN_PX)
    # Step 2: texel centres to road places, clamped onto the strip.
    along = np.clip((np.arange(r0, r1) + 0.5) * texel_m - strip.y0, 0.0, strip.length_m)
    across = np.clip((np.arange(c0, c1) + 0.5) * texel_m - strip.x0, 0.0, strip.width_m)
    s = (start + along)[:, None]
    width = track.at(s, track.width)
    x = np.minimum(across[None, :], width)
    block = Block(s, x, width, track.at(s, track.line), texel_m)
    return slice(r0, r1), slice(c0, c1), block


def paint_block(
    block: Block, track: WearTrack, features: Features, markings: Markings
) -> tuple[tuple[np.ndarray, np.ndarray], np.ndarray, np.ndarray]:
    """((colour, alpha), normal, maps) of one block, uint8 (rows, cols, 3) or (rows, cols)."""
    # Step 1: the features and the painted lines, drawn into their own layers.
    shape = np.broadcast(block.s, block.x).shape
    names = ("patch", "sealant", "crack", "joint", "marks", "paint")
    out = {name: np.zeros(shape) for name in names}
    out["tone"] = np.ones(shape)
    paint_patches(block, features.patches, out)
    paint_cracks(block, features.cracks, out)
    paint_seams(block, features.seams, out)
    paint_marks(block, features.marks, out)
    paint_stripes(block, markings, out)
    # Step 2: the continuous layers.
    loads = {
        "cornering": track.at(block.s, track.cornering_g),
        "braking": track.at(block.s, track.braking_g),
        "brake_zone": track.at(block.s, track.braking_zone()),
        "accel": track.at(block.s, track.accel_g),
        "turn": np.sign(track.at(block.s, track.turn)),
        "speed": track.at(block.s, track.speed),
    }
    out["rubber"] = layers.rubber(block, loads)
    out["marbles"] = layers.marbles(block, loads)
    out["dust"] = layers.dust(block) * (1.0 - out["rubber"])
    joints, lane_tone = layers.lanes(block, features.seams)
    out["joint"] = np.maximum(out["joint"], joints)
    out["tone"] *= lane_tone * layers.tone(block, track.lap_m)
    # Step 3: what is left of the paint after the traffic over it.
    out["painted"] = paint_wear(block, out)
    paint = paint_texels(block, out)
    return colour_of(out, paint), normal_of(block, out), maps_of(out)


def colour_of(out: dict[str, np.ndarray], paint: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """(colour, alpha) texels: darkening, sealant and dust, then the `paint` left on top."""
    value = out["tone"].copy()
    for name, strength in DARKENING.items():
        value *= 1.0 - strength * out[name]
    value = value * (1.0 - out["sealant"]) + SEALANT_TONE * out["sealant"]
    dust = (DUST_STRENGTH * out["dust"])[..., None]
    rgb = value[..., None] * (1.0 - dust) + np.asarray(DUST_RGB) * dust
    rgb, alpha = with_paint(rgb, paint, out)
    return _bytes(rgb * NEUTRAL), _bytes(alpha)


def normal_of(block: Block, out: dict[str, np.ndarray]) -> np.ndarray:
    """Tangent-space normal texels from the layers' height field."""
    # Step 1: height in metres from every layer that lifts or sinks the surface.
    height = HEIGHT_M["undulation"] * fbm(block.s, block.x, UNDULATION)
    height = height - HEIGHT_M["rut"] * out["rubber"]
    for name in ("sealant", "patch", "crack", "painted"):
        height = height + HEIGHT_M[name] * out[name]
    # Step 2: slopes along v (rows) and u (columns), then the unit normal.
    if min(height.shape) < 2:
        return np.full((*height.shape, 3), FLAT_NORMAL, dtype=np.uint8)
    dv, du = np.gradient(height, block.texel_m)
    vectors = np.stack([-du * NORMAL_GAIN, -dv * NORMAL_GAIN, np.ones_like(du)], axis=-1)
    vectors /= np.linalg.norm(vectors, axis=-1, keepdims=True)
    return _bytes(vectors * 0.5 + 0.5)


def maps_of(out: dict[str, np.ndarray]) -> np.ndarray:
    """Specular, gloss and reflection texels from the layers."""
    spec = np.full(out["tone"].shape, MAPS_BASE[0])
    gloss = np.full(out["tone"].shape, MAPS_BASE[1])
    for name, (spec_gain, gloss_gain) in MAPS_GAIN.items():
        spec = spec + spec_gain * out[name]
        gloss = gloss + gloss_gain * out[name]
    return _bytes(np.stack([spec, gloss, np.full_like(spec, MAPS_BASE[2])], axis=-1))


def _bytes(values: np.ndarray) -> np.ndarray:
    """Values in [0, 1] as rounded uint8 (clipped first)."""
    return np.asarray(np.rint(np.clip(values, 0.0, 1.0) * 255.0), dtype=np.uint8)
