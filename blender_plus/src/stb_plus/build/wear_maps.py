"""The road's wear: its layer masks over the road atlas, composed into the wear maps.

`road_wear` lays the racing line on the road (`wear_track`), places the lap's one-off
features (`wear_features`), then fills each chunk's strip of the atlas texel by texel
with the layer fields: the continuous layers (`wear_layers`), the features
(`wear_paint`) and the painted lines (`wear_lines`). The fields go into the masks
(`stb_plus.surface`), the layered material's inputs, and `surface.compose` makes the three
wear maps from them (colour with the paint in its alpha, macro normal, specular maps),
each the same side as the masks in the atlas's UV layout (first row is v = 0).

Strips are filled `MARGIN_PX` texels beyond their edges (the road place clamped), so
filtering and mips never pull in the empty atlas between strips.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.build import wear_layers as layers
from stb_plus.build.markings import Markings
from stb_plus.build.road import RoadGrid
from stb_plus.build.road_atlas import ATLAS_PX, RoadAtlas, Strip, chunk_extents
from stb_plus.build.wear_check import rubber_report
from stb_plus.build.wear_features import Features, wear_features
from stb_plus.build.wear_lines import GRIME_NOISE, paint_stripes, paint_wear
from stb_plus.build.wear_loads import Drive, as_drive
from stb_plus.build.wear_noise import NoiseSpec, fbm
from stb_plus.build.wear_paint import Block, paint_cracks, paint_marks, paint_patches, paint_seams
from stb_plus.build.wear_track import WearTrack, loads_source, wear_track
from stb_plus.core import AiLine
from stb_plus.surface import (
    MASK_IMAGES,
    RECIPE,
    RoadLayers,
    WearMaps,
    blank_layers,
    compose,
    encode_image,
)

WEAR_PX = ATLAS_PX * 2
"""Most texels along each side of the wear maps (Cholla r2: 6 cm per wear texel)."""
MIN_WEAR_PX = 256
"""Fewest texels along each side of the wear maps."""
FINEST_TEXEL_M = 0.03
"""Wear texels are never finer than this: a small road gets a smaller image."""
MARGIN_PX = 8
"""Texels each strip is filled beyond its edges."""
UNDULATION = NoiseSpec(2.5, 131, octaves=3)
"""The long, low waves every paved road has (the relief field)."""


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
    (`road_markings`); None paints none. The maps carry the masks they came from.
    """
    return compose(road_layers(grid, atlas, drive, markings), RECIPE)


def road_layers(
    grid: RoadGrid,
    atlas: RoadAtlas,
    drive: AiLine | Drive | None,
    markings: Markings | None = None,
) -> RoadLayers:
    """The wear masks of the conformed `grid` laid out by `atlas` (see `road_wear`)."""
    # Step 1: the line and loads per row, and the lap's features.
    drive = as_drive(drive)
    track = wear_track(grid, drive.line, drive.loads)
    features = wear_features(track)
    # Step 2: blank masks (a road with no wear), then each strip's texels from its road places.
    side = wear_side(atlas.span_m)
    out = blank_layers(side, atlas.span_m / side)
    blank = Markings((), (), 0.0)
    for strip, (_, _, start) in zip(atlas.strips, chunk_extents(grid), strict=True):
        rows, cols, block = strip_block(strip, start, track, (atlas.span_m, side))
        fields = layer_fields(block, track, features, markings or blank)
        for image in MASK_IMAGES:
            out.images[image][rows, cols] = encode_image(fields, image)
    out = replace(out, source=loads_source(drive.line, drive.loads))
    return replace(out, report=rubber_report(grid, atlas, out, track))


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


def layer_fields(
    block: Block, track: WearTrack, features: Features, markings: Markings
) -> dict[str, np.ndarray]:
    """Every wear field (`stb_plus.surface.MASK_IMAGES`) of one block, (rows, cols) each."""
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
    # Step 3: the noise fields, and what is left of the paint after the traffic over it.
    out["relief"] = fbm(block.s, block.x, UNDULATION)
    out["grime"] = fbm(block.s, block.x, GRIME_NOISE)
    out["painted"] = paint_wear(block, out)
    return out
