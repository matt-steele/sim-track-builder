"""The tree bands and their mix reach the scatter placed again on the terrain (T-109, T-89)."""

from dataclasses import replace

import numpy as np

from stb_plus.build import prepare, prepare_terrain, with_terrain_scatter
from stb_plus.scatter import BandMix
from stb_plus.terrain import TerrainOptions, TerrainSources
from test_build_kn5_export import _document
from test_build_scatter import _package


def test_the_terrain_scatter_carries_the_tree_bands_and_their_mix(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package)
    part = prepare_terrain(package, TerrainSources(), TerrainOptions(reach_m=200.0, paint_px=64))

    def nowhere(edge, distance):
        return BandMix(np.zeros(len(edge)), np.zeros((len(edge), 4)))

    marked = replace(plan.scatter.site, in_band=lambda edge, distance: edge > 0, band_mix=nowhere)
    grown = with_terrain_scatter(
        replace(plan, terrain=part, scatter=replace(plan.scatter, site=marked)), package
    )
    assert grown.scatter.site.in_band is marked.in_band
    assert grown.scatter.site.band_mix is nowhere
