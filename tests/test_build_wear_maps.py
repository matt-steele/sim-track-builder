"""Wear maps (Road surface slice; FR-9, NFR-7): colour, normal and maps over the atlas."""

import numpy as np

from stb_plus.build import road_atlas
from stb_plus.build.road_atlas import chunk_extents
from stb_plus.build.wear_maps import (
    FINEST_TEXEL_M,
    FLAT_NORMAL,
    MIN_WEAR_PX,
    NEUTRAL,
    WEAR_PX,
    colour_of,
    maps_of,
    normal_of,
    road_wear,
    strip_block,
    wear_side,
)
from stb_plus.build.wear_track import wear_track
from test_build_wear_paint import block
from wear_builders import circle_grid, circle_line


def test_wear_side_is_a_power_of_two_no_finer_than_the_limit():
    assert wear_side(1.0) == MIN_WEAR_PX
    assert wear_side(10_000.0) == WEAR_PX
    side = wear_side(100.0)
    assert side & (side - 1) == 0
    assert 100.0 / side >= FINEST_TEXEL_M > 100.0 / (side * 2)


def test_road_wear_is_deterministic_and_marks_only_the_strips():
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    line = circle_line(speed=30.0, offset=2.0)
    first, second = road_wear(grid, atlas, line), road_wear(grid, atlas, line)
    for name in ("colour", "normal", "maps"):
        assert np.array_equal(getattr(first, name), getattr(second, name))
    side = first.colour.shape[0]
    assert first.colour.shape == first.normal.shape == first.maps.shape == (side, side, 3)
    # The last row lies in the gap beyond every strip: untouched, neutral and flat.
    assert np.all(first.colour[-1] == round(NEUTRAL * 255))
    assert np.all(first.normal[-1] == FLAT_NORMAL)
    # Inside the strips the wear varies.
    assert first.colour.min() < 150
    assert first.colour.max() > round(NEUTRAL * 255)


def test_strip_block_maps_texels_to_road_places_with_a_margin():
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    track = wear_track(grid, None)
    strip, (_, _, start) = atlas.strips[0], chunk_extents(grid)[0]
    rows, cols, b = strip_block(strip, start, track, (atlas.span_m, 512))
    assert rows.start == 0  # clamped at the image edge
    assert b.s.shape[0] == rows.stop - rows.start
    assert b.x.shape == (rows.stop - rows.start, cols.stop - cols.start)
    assert start <= b.s.min() <= start + atlas.span_m / 512
    assert b.x.min() <= atlas.span_m / 512
    assert b.x.max() <= b.width.max()


def test_compose_darkens_with_rubber_and_lightens_with_dust():
    b = block()
    shape = b.x.shape
    out = {
        k: np.zeros(shape)
        for k in ("rubber", "marks", "marbles", "joint", "crack", "sealant", "dust", "patch")
    }
    out["tone"] = np.ones(shape)
    plain = colour_of(out)
    assert np.all(plain == round(NEUTRAL * 255))
    out["rubber"][:, :10] = 1.0
    out["dust"][:, -10:] = 1.0
    colour = colour_of(out)
    assert colour[0, 0, 0] < plain[0, 0, 0]
    assert colour[0, -1, 0] > plain[0, -1, 0]
    maps = maps_of(out)
    assert maps[0, 0, 1] > maps[0, 50, 1] > maps[0, -1, 1]  # rubber glossier, dust duller
    out["sealant"][100:102] = 1.0
    normal = normal_of(b, out)
    assert normal.shape == (*shape, 3)
    assert np.abs(normal[99, 50].astype(int) - FLAT_NORMAL).max() > 3  # a ridge tilts
    tiny = type(b)(b.s[:1], b.x[:1], b.width[:1], b.line[:1], b.texel_m)
    flat = normal_of(tiny, {k: v[:1] for k, v in out.items()})
    assert np.all(flat == FLAT_NORMAL)
