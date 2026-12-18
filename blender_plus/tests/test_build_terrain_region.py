"""The ground is painted for the scatter's region (T-79; FR-8, FR-9)."""

from dataclasses import replace

from stb_plus.build import prepare, terrain_and_scatter
from stb_plus.terrain import TerrainOptions, TerrainSources
from test_build_scatter import _package, _tagged


def test_terrain_and_scatter_paint_the_ground_for_the_scatters_region(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_tagged("desert"), package)
    sources, options = TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64)
    with_both = terrain_and_scatter(plan, package, sources, options)
    assert with_both.scatter.choice.region == "arid"
    assert with_both.terrain.region == "arid"
    assert with_both.terrain.paint.pack.name == "tier2_terrain_arid"
    # No first scatter: the second picks the default region, and the ground follows it.
    late = terrain_and_scatter(replace(plan, scatter=None), package, sources, options)
    assert late.terrain.region == late.scatter.choice.region == "temperate"
    assert late.terrain.paint.pack.name == "tier2_terrain_temperate"
