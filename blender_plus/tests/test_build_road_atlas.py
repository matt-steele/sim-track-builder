"""Road atlas (T-20; FR-9, NFR-7): isotropic UVs, no overlaps, asphalt seams that line up."""

import sys

import numpy as np
import pytest

from stb_plus.build import ATLAS_PX, road_atlas, road_grid
from stb_plus.build.road_atlas import chunk_extents, layout
from test_build_road import straight_document

atlas_module = sys.modules["stb_plus.build.road_atlas"]

TILE = 2.0


def _grid(count=301, spacing=2.0):
    """A straight 10 m wide road, 600 m long by default: three chunks."""
    return road_grid(straight_document(count=count, spacing=spacing))


def test_every_chunk_gets_isotropic_uvs_inside_the_atlas():
    grid = _grid()
    atlas = road_atlas(grid, TILE)
    assert len(atlas.uvs) == len(atlas.strips) == 3
    for uvs, (across, along, _) in zip(atlas.uvs, chunk_extents(grid), strict=True):
        assert np.all((uvs >= 0.0) & (uvs <= 1.0))
        metres = uvs * atlas.span_m
        # One metre across and one metre along are the same UV distance.
        assert np.allclose(metres[:, 0] - metres[0, 0], across.reshape(-1))
        assert np.allclose(metres[:, 1] - metres[0, 1], along.reshape(-1))
    assert atlas.detail_multiplier == pytest.approx(atlas.span_m / TILE)
    assert atlas.metres_per_texel == pytest.approx(atlas.span_m / ATLAS_PX)


def test_strips_never_overlap_and_keep_a_gap():
    atlas = road_atlas(_grid(count=801), TILE)  # 1.6 km: several columns
    boxes = [(s.x0, s.y0, s.x0 + s.width_m, s.y0 + s.length_m) for s in atlas.strips]
    assert len({b[0] for b in boxes}) > 1
    for i, a in enumerate(boxes):
        assert a[2] <= atlas.span_m
        assert a[3] <= atlas.span_m
        for b in boxes[i + 1 :]:
            apart_x = a[2] + TILE <= b[0] + 1e-9 or b[2] + TILE <= a[0] + 1e-9
            apart_y = a[3] + TILE <= b[1] + 1e-9 or b[3] + TILE <= a[1] + 1e-9
            assert apart_x or apart_y, (a, b)


def test_the_asphalt_tile_lines_up_across_chunk_seams():
    # The detail texture repeats every tile: a seam row's position within the tile
    # must be the same in both chunks that share it.
    grid = _grid(count=801)
    atlas = road_atlas(grid, TILE)
    columns = grid.shape[1]
    for first, second in zip(atlas.uvs, atlas.uvs[1:], strict=False):
        end = first[-columns:] * atlas.span_m / TILE
        start = second[:columns] * atlas.span_m / TILE
        offset = np.mod(end - start, 1.0)  # whole tiles apart: 0, or 1 after rounding
        assert np.all(np.minimum(offset, 1.0 - offset) < 1e-6)


def test_layout_starts_new_columns_and_refuses_what_cannot_fit():
    sizes = [(10.0, 60.0, 0.0), (10.0, 60.0, 60.0), (10.0, 60.0, 121.0)]
    strips = layout(sizes, TILE, span_m=130.0)
    assert [s.x0 for s in strips] == [0.0, 0.0, 12.0]
    assert strips[1].y0 == 62.0  # 60 + 2 m gap, already 0 mod 2 like s = 60
    assert strips[2].y0 == 1.0  # s = 121 is 1 m into a tile
    assert layout(sizes, TILE, span_m=50.0) == []


def test_a_road_that_cannot_fit_is_refused(monkeypatch):
    monkeypatch.setattr(atlas_module, "MAX_FIT_STEPS", 0)
    with pytest.raises(ValueError, match="does not fit"):
        road_atlas(_grid(), TILE)
