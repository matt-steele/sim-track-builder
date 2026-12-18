"""Wear maps (Road surface slice; FR-9, NFR-7): colour, normal and maps over the atlas."""

import numpy as np

from stb_plus.build import road_atlas, road_grid
from stb_plus.build.markings import Markings, road_markings
from stb_plus.build.road_atlas import chunk_extents
from stb_plus.build.wear_features import wear_features
from stb_plus.build.wear_maps import (
    FINEST_TEXEL_M,
    MIN_WEAR_PX,
    WEAR_PX,
    layer_fields,
    road_layers,
    road_wear,
    strip_block,
    wear_side,
)
from stb_plus.build.wear_track import wear_track
from stb_plus.surface.masks import MASK_IMAGES
from stb_plus.surface.recipe import NEUTRAL, RECIPE, compose
from wear_builders import circle_document, circle_grid, circle_line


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
    for name in ("colour", "normal", "maps", "alpha"):
        assert np.array_equal(getattr(first, name), getattr(second, name))
    side = first.colour.shape[0]
    assert first.colour.shape == first.normal.shape == first.maps.shape == (side, side, 3)
    # The last row lies in the gap beyond every strip: untouched, neutral and flat.
    assert np.all(first.colour[-1] == round(NEUTRAL * 255))
    assert np.all(first.normal[-1] == (128, 128, 255))
    # Inside the strips the wear varies.
    assert first.colour.min() < 150
    assert first.colour.max() > round(NEUTRAL * 255)
    # Without markings nothing is painted.
    assert first.alpha.shape == (side, side)
    assert not first.alpha.any()


def test_road_wear_paints_the_markings_into_the_alpha():
    # Painted lines slice (T-56): edge lines show in the alpha and lift the colour.
    document = circle_document()
    grid = road_grid(document)
    atlas = road_atlas(grid, 2.0)
    markings = road_markings(document, grid)
    painted = road_wear(grid, atlas, None, markings)
    plain = road_wear(grid, atlas, None)
    assert painted.alpha.max() == round(RECIPE.paint_alpha * 255)
    lines = painted.alpha > 128

    def drawn(maps):
        # What the shader draws over a mid-grey detail: colour x (detail where alpha is 0).
        a = maps.alpha[lines][:, None] / 255.0
        return (maps.colour[lines] / 255.0 / NEUTRAL * ((1 - a) * RECIPE.detail_mean + a)).mean()

    assert drawn(painted) > 2.0 * drawn(plain)
    assert painted.normal[lines].mean() != plain.normal[lines].mean()
    assert not painted.alpha[-1].any()  # the gap beyond the strips stays unpainted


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


def test_road_layers_hold_every_field_and_compose_into_the_wear_maps():
    # FR-35: the masks are the layered material's inputs; the maps are composed from them.
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    line = circle_line(speed=30.0, offset=2.0)
    layers = road_layers(grid, atlas, line)
    assert set(layers.images) == set(MASK_IMAGES)
    assert layers.texel_m == atlas.span_m / layers.side
    worn = road_wear(grid, atlas, line)
    assert worn.layers is not None
    for name, image in layers.images.items():
        assert np.array_equal(worn.layers.images[name], image)
    again = compose(layers)
    assert np.array_equal(again.colour, worn.colour)
    assert np.array_equal(again.normal, worn.normal)
    # The rubber is laid on the strips, and the gap beyond them is a road with no wear.
    assert layers.field("rubber").max() > 0.5
    assert layers.field("rubber")[-1].max() == 0.0
    assert np.allclose(layers.field("tone")[-1], 1.0, atol=0.01)


def test_layer_fields_give_every_mask_field_in_its_range():
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    track = wear_track(grid, circle_line(speed=30.0))
    strip, (_, _, start) = atlas.strips[0], chunk_extents(grid)[0]
    _, _, b = strip_block(strip, start, track, (atlas.span_m, 512))
    fields = layer_fields(b, track, wear_features(track), Markings((), (), 0.0))
    every = {name for names in MASK_IMAGES.values() for name in names}
    assert every <= set(fields)
    for name in every - {"tone", "grime", "relief"}:
        assert fields[name].min() >= 0.0, name
        assert fields[name].max() <= 1.0, name
    assert 0.8 < fields["tone"].mean() < 1.2
    assert fields["relief"].min() >= -1.0
    assert fields["relief"].max() <= 1.0


def test_the_masks_record_what_drove_the_rubber():
    # FR-35, FR-40: the lower-fidelity curvature fallback is reported, not silent.
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    assert road_layers(grid, atlas, circle_line(speed=30.0)).source == "aiLine"
    assert road_layers(grid, atlas, None).source == "curvature"


def test_normals_inside_the_strips_match_a_per_strip_gradient():
    # Whole-image central differences only differ from each strip's own gradient in the
    # outermost texel of its margin, outside the road's UV islands.
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    layers = road_layers(grid, atlas, circle_line(speed=30.0))
    worn = compose(layers)
    strip = atlas.strips[0]
    texel = layers.texel_m
    r0, c0 = int(strip.y0 / texel), int(strip.x0 / texel)
    r1, c1 = int((strip.y0 + strip.length_m) / texel), int((strip.x0 + strip.width_m) / texel)
    rows = slice(max(0, r0 - 1), r1 + 1)
    fields = {n: layers.field(n, rows)[:, max(0, c0 - 1) : c1 + 1] for n in RECIPE.height_m}
    height = sum(np.float32(m) * fields[n] for n, m in RECIPE.height_m.items())
    dv, du = np.gradient(height, texel)
    vectors = np.stack([-du * RECIPE.normal_gain, -dv * RECIPE.normal_gain, np.ones_like(du)], -1)
    vectors /= np.linalg.norm(vectors, axis=-1, keepdims=True)
    reference = np.rint((vectors * 0.5 + 0.5) * 255).astype(int)[1:-1, 1:-1]
    inside = worn.normal[rows, max(0, c0 - 1) : c1 + 1].astype(int)[1:-1, 1:-1]
    assert np.abs(inside - reference).max() <= 1
