"""Painted run-off bands behind the kerbs (T-64, T-83, FR-9, FR-25; TRACKSIDE.md section 3)."""

from dataclasses import replace

import numpy as np
import pytest

from runoff_builders import square_area, straight_edges
from stb_plus.library import load_catalogue
from stb_plus.runoff import (
    SCHEMES,
    STYLES,
    BandSite,
    Paint,
    TrackEdges,
    build_runoff,
    chart_atlas,
    kerb_outline,
    paint_colour,
    scheme_for,
)
from stb_plus.runoff.macro import MacroJob, chart_pixels, chart_rect
from stb_plus.runoff.paint import band_cover, painted, stripe_colour

PAVED = next(s.macro for s in STYLES if s.surface == "RUNOFF")
BAND = PAVED.paint


def _kerb(x0: float = 5.0, width: float = 1.0, length: float = 40.0) -> np.ndarray:
    """Two triangles of a flat kerb strip from x0 to x0 + width, z from 10 to 10 + length."""
    a, b = [x0, 0, 10], [x0 + width, 0, 10]
    c, d = [x0 + width, 0, 10 + length], [x0, 0, 10 + length]
    return np.array([[a, c, b], [a, d, c]], dtype=float)


def test_the_paved_style_paints_a_band_with_a_library_paint_colour():
    assert BAND is not None
    catalogue = load_catalogue()
    colour = paint_colour(catalogue.materials[BAND.materials[0]])
    # Green paint: the green channel leads, every factor is a share of 255.
    assert colour[1] > colour[0]
    assert colour[1] > colour[2]
    assert all(0 < c < 1 for c in colour)
    # Only paved run-off is painted.
    assert [s.surface for s in STYLES if s.macro.paint is not None] == ["RUNOFF"]


def test_paint_colour_refuses_a_recipe_without_a_flat_diffuse():
    catalogue = load_catalogue()
    with pytest.raises(ValueError, match="not a flat paint colour"):
        paint_colour(catalogue.materials["asphalt_sealed"])


def test_kerb_outline_lies_along_every_edge_at_most_a_step_apart():
    outline = kerb_outline(_kerb(), step_m=0.25)
    # Every spot on the kerb's outer side has an outline point within a step.
    side = np.stack([np.full(400, 6.0), np.linspace(10.0, 50.0, 400)], axis=1)
    gaps = np.linalg.norm(side[:, None, :] - outline.points[None, :, :], axis=2).min(axis=1)
    assert gaps.max() <= 0.25
    assert outline.points[:, 1].min() == pytest.approx(10.0)
    assert outline.points[:, 1].max() == pytest.approx(50.0)
    assert len(outline.s) == len(outline.points)
    # Shared edges are not repeated.
    assert len(np.unique(np.round(outline.points, 6), axis=0)) == len(outline.points)
    assert len(kerb_outline(np.zeros((0, 3, 3))).points) == 0


def test_band_cover_is_full_inside_the_band_and_none_past_its_edge():
    no_wear = replace(BAND, wear=0.0)
    distance = np.array([0.0, 1.0, no_wear.width_m - no_wear.edge_m, no_wear.width_m, 5.0])
    world = (np.zeros(5), np.zeros(5))
    cover = band_cover(no_wear, distance, world, 3)
    assert cover[:3] == pytest.approx([1.0, 1.0, 1.0])
    assert cover[3] == pytest.approx(0.5)
    assert cover[4] == 0.0
    # Wear takes some paint away in patches, never more than `wear`.
    x, z = np.meshgrid(np.linspace(0, 200, 300), np.linspace(0, 200, 300))
    worn = band_cover(BAND, np.zeros_like(x), (x, z), 3)
    assert worn.min() >= 1.0 - BAND.wear - 1e-9
    assert worn.min() < 0.9
    assert (worn == 1.0).mean() > 0.3


def test_painted_keeps_the_grounds_variation_and_blends_by_cover():
    colour = np.array([[0.3, 0.5, 0.3]] * 3)
    rgb = np.array([[0.8, 0.8, 0.8], [0.4, 0.4, 0.4], [0.8, 0.8, 0.8]])
    out = painted(rgb, np.array([1.0, 1.0, 0.0]), colour, 0.8)
    assert out[0] == pytest.approx([0.3, 0.5, 0.3])
    # Half as bright ground, half as bright paint.
    assert out[1] == pytest.approx([0.15, 0.25, 0.15])
    assert out[2] == pytest.approx(rgb[2])


def test_the_macro_paints_green_behind_the_kerb_only():
    # A paved chart from x = 6 to 30 beside a kerb from x = 5 to 6 along the road.
    atlas = chart_atlas([np.array([[6.0, 0.0, 10.0], [30.0, 0.0, 50.0]])], 3.0)
    paint = Paint(replace(BAND, wear=0.0), ((0.2, 0.6, 0.2),), kerb_outline(_kerb()))
    plain = chart_pixels(atlas, atlas.charts[0], MacroJob(PAVED, straight_edges(), 1))
    job = MacroJob(PAVED, straight_edges(), 1, paint)
    pixels = chart_pixels(atlas, atlas.charts[0], job).astype(float)
    _, _, col0, col1 = chart_rect(atlas, atlas.charts[0])
    chart = atlas.charts[0]
    x = (np.arange(col0, col1) + 0.5) * atlas.metres_per_texel - chart.u0_m + chart.x0
    near = (x > 6.3) & (x < 6.0 + BAND.width_m - BAND.edge_m)
    far = x > 6.0 + BAND.width_m + BAND.edge_m
    rows = slice(pixels.shape[0] // 3, 2 * pixels.shape[0] // 3)
    band = pixels[rows][:, near]
    assert (band[..., 1] > band[..., 0] + 20).mean() > 0.95
    assert np.array_equal(pixels[rows][:, far], plain[rows][:, far].astype(float))


def test_build_paints_only_with_kerbs_and_a_band():
    areas = [square_area("1RUNOFF0", "RUNOFF", (6.0, 10.0), 12.0)]
    kerbs = BandSite(kerb_outline(_kerb()))
    painted_build = build_runoff(areas, straight_edges(), kerbs)
    plain = build_runoff(areas, straight_edges())
    empty = build_runoff(
        areas, straight_edges(), BandSite(TrackEdges(np.zeros((0, 2)), np.zeros(0)))
    )
    green = painted_build.surfaces[0].macro[..., 1].astype(int)
    red = painted_build.surfaces[0].macro[..., 0].astype(int)
    assert (green - red > 20).any()
    assert np.array_equal(plain.surfaces[0].macro, empty.surfaces[0].macro)
    assert not np.array_equal(plain.surfaces[0].macro, painted_build.surfaces[0].macro)
    # Gravel has no band, so kerbs change nothing there.
    gravel = [square_area("1GRAVEL0", "GRAVEL", (6.0, 10.0), 12.0)]
    assert np.array_equal(
        build_runoff(gravel, straight_edges(), kerbs).surfaces[0].macro,
        build_runoff(gravel, straight_edges()).surfaces[0].macro,
    )


def test_stripe_colour_holds_each_stripes_colour_and_blends_at_the_seams():
    band = next(s.band for s in SCHEMES if s.name == "blue_red")
    colours = ((0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0))
    paint = Paint(band, colours, kerb_outline(_kerb()))
    seams = np.cumsum([s.width_m for s in band.stripes])
    middles = seams - np.array([s.width_m for s in band.stripes]) / 2.0
    out = stripe_colour(paint, middles)
    assert out == pytest.approx(np.array(colours))
    # Half way at a seam, and the last colour holds past the band (cover ends it there).
    assert stripe_colour(paint, np.array([seams[0]]))[0] == pytest.approx([0.5, 0.0, 0.5])
    assert stripe_colour(paint, np.array([20.0]))[0] == pytest.approx(colours[-1])
    # A one-stripe band is one colour everywhere.
    green = Paint(BAND, ((0.2, 0.6, 0.2),), kerb_outline(_kerb()))
    assert stripe_colour(green, np.array([0.0, 9.0])) == pytest.approx(
        np.array([[0.2, 0.6, 0.2]] * 2)
    )


def test_schemes_are_picked_by_tag_and_default_to_green():
    assert scheme_for(()).name == "green"
    assert scheme_for(["circuit", "desert"]).band == BAND
    assert scheme_for(["circuit", " Paul-Ricard "]).name == "blue_red"
    blue_red = scheme_for(["blue-red-runoff"]).band
    assert blue_red.materials[0] == "runoff_paint_blue"
    assert blue_red.width_m == pytest.approx(8.0)
    # Every scheme's paints are flat colours in the library.
    catalogue = load_catalogue()
    for scheme in SCHEMES:
        for name in scheme.band.materials:
            assert all(0 < c < 1 for c in paint_colour(catalogue.materials[name]))


def test_build_paints_the_tracks_band_in_blue_then_red():
    areas = [square_area("1RUNOFF0", "RUNOFF", (6.0, 10.0), 12.0)]
    band = replace(scheme_for(["ricard"]).band, wear=0.0)
    macro = build_runoff(areas, straight_edges(), BandSite(kerb_outline(_kerb()), band))
    pixels = macro.surfaces[0].macro[..., :3].astype(int)
    blue = (pixels[..., 2] - pixels[..., 0] > 30).sum()
    red = (pixels[..., 0] - pixels[..., 2] > 30).sum()
    assert blue > 0
    assert red > 0
