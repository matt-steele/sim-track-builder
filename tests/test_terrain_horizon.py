"""The horizon band from the terrain's edge to the skyline (T-51; FR-18)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.core import Material, encode_dds
from stb_plus.terrain import (
    HORIZON_MATERIAL,
    HORIZON_TEXTURE,
    GridField,
    TerrainOptions,
    TerrainSources,
    build_horizon,
    build_terrain,
    default_terrain_look,
    far_field,
    mean_rgb,
    paint_horizon,
)
from stb_plus.terrain.horizon import horizon_material, layer_colours
from terrain_builders import artefact, sheet


@pytest.fixture(scope="module")
def terrain():
    """A small terrain round a 100 m sheet, out to 200 m, on a real-height artefact."""
    sources = TerrainSources(None, artefact(origin=(-600.0, -600.0), shape=(121, 121)))
    ground = [sheet((0.0, 100.0, 0.0, 100.0), 10, 2.0)]
    return build_terrain(
        ground, sources, TerrainOptions(reach_m=200.0, relief_detail=False, erosion=None)
    ), sources


def test_horizon_shares_the_terrains_outer_ring_and_reaches_out(terrain):
    build, sources = terrain
    band = build_horizon(build, far_field(sources.artefact), 2000.0)
    n = band.border_count
    assert n == len(build.outer.u)
    assert np.array_equal(band.positions[:n], build.positions[-n:])
    assert band.distance_m.max() == pytest.approx(2000.0)
    # Every triangle faces up (anticlockwise seen from above).
    a, b, c = (band.positions[band.triangles[:, k]] for k in range(3))
    assert (np.cross(b - a, c - a)[:, 1] > 0.0).all()
    # The artefact is flat at 500 m, so the band sits at the seam's own height.
    assert np.allclose(band.positions[n:, 1], np.median(band.positions[:n, 1]))


def test_horizon_without_real_heights_is_flat_and_refuses_a_short_reach(terrain):
    build, _ = terrain
    band = build_horizon(build, None, 1000.0)
    assert np.allclose(band.positions[band.border_count :, 1], np.median(build.positions[:, 1]))
    with pytest.raises(ValueError, match="outer ring"):
        build_horizon(build, None, 150.0)
    with pytest.raises(ValueError, match="outer ring"):
        build_horizon(replace(build, outer=None), None)


def test_horizon_heights_follow_the_real_ground_shifted_to_the_seam(terrain):
    build, _ = terrain
    slope = GridField((-3000.0, -3000.0), 100.0, np.add.outer(np.zeros(61), np.arange(61.0)))
    band = build_horizon(build, slope, 2000.0)
    seam = band.positions[: band.border_count]
    shift = np.median(seam[:, 1] - slope.bilinear(seam[:, 0], seam[:, 2]))
    rest = band.positions[band.border_count :]
    assert np.allclose(rest[:, 1], slope.bilinear(rest[:, 0], rest[:, 2]) + shift)


def test_horizon_paint_mixes_layer_colours_under_a_stock_shader(terrain):
    build, _ = terrain
    look = default_terrain_look()
    band = build_horizon(build, None, 1000.0)
    bare = mean_rgb(look.pack.textures["bare"].data)
    paint = paint_horizon(band, look)
    assert paint.material.name == HORIZON_MATERIAL
    assert paint.material.shader == "ksPerPixel"
    assert paint.material.samplers == {"txDiffuse": HORIZON_TEXTURE}
    assert [t.name for t in paint.textures] == [HORIZON_TEXTURE]
    assert paint.uvs.shape == (len(band.positions), 2)
    assert paint.uvs.min() >= 0.0
    assert paint.uvs.max() <= 1.0
    # All bare ground: every texel is the bare layer's mean colour.
    assert np.allclose(paint.mask[:, :, :3].reshape(-1, 3).mean(axis=0), bare, atol=2.0)


def test_layer_colours_are_the_scans_means_and_lit_as_the_editor():
    look = default_terrain_look()
    colours = layer_colours(look.pack)
    assert colours.shape == (4, 3)
    assert np.allclose(colours[3], mean_rgb(look.pack.textures["bare"].data))
    assert np.allclose(colours[0], mean_rgb(look.pack.textures["near"].data))
    flat = encode_dds(np.full((4, 4, 3), 40, np.uint8), "BC1")
    assert np.allclose(mean_rgb(flat), 40.0, atol=1.0)  # BC1 rounds to 565
    editor = Material("grass", "ksMultilayer_fresnel_nm", 0, False, 0, {"ksAmbient": 0.4}, {})
    assert horizon_material(editor).properties["ksAmbient"] == 0.4
    assert horizon_material(None).properties["ksAmbient"] == 0.6
