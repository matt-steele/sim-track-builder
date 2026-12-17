"""The ground an ingest covers (T-23; FR-18): track extent, margin, snapping, limits."""

import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.ingest import AreaError, GeoFrame, Grid, grid_over, track_points
from stb_plus.ingest.area import MAX_GRID_NODES

CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/cholla_ridge_r2"


def sample(x, z):
    return {"p": [x, 0.0, z]}


DOCUMENT = {
    "centreline": {"samples": [sample(0, 0), sample(95, -40)]},
    "areas": [{"outline": [sample(-12, 5)]}],
}


def test_points_take_plan_north_as_minus_z():
    assert list(track_points(DOCUMENT)) == [(0.0, 0.0), (95.0, 40.0), (-12.0, -5.0)]


def test_grid_covers_the_extent_plus_margin_snapped_to_the_spacing():
    grid = grid_over(DOCUMENT, spacing_m=10.0, margin_m=20.0)
    # Extent east -12..95, north -5..40; plus 20 m: -32..115 and -25..60.
    assert grid.origin_m == (-40.0, -30.0)
    assert (grid.cols, grid.rows) == (17, 10)
    east, north = grid.nodes()
    assert east.shape == (10, 17)
    assert east[0, -1] >= 115.0
    assert north[-1, 0] >= 60.0


def test_small_moves_keep_the_same_nodes():
    moved = {**DOCUMENT, "centreline": {"samples": [sample(1, 0), sample(94, -40)]}}
    assert grid_over(moved, 10.0, 20.0).origin_m == grid_over(DOCUMENT, 10.0, 20.0).origin_m


def test_grid_json_matches_the_heightmap_fields():
    grid = Grid((-40.0, -30.0), 10.0, 17, 10)
    assert grid.to_json() == {"originM": [-40.0, -30.0], "spacingM": 10.0, "cols": 17, "rows": 10}


def test_lonlat_bounds_hold_every_node():
    grid = Grid((-500.0, -400.0), 50.0, 21, 17)
    frame = GeoFrame(34.9, -117.85, 20.0)
    west, south, east, north = grid.lonlat_bounds(frame)
    lon, lat = frame.to_lonlat(*grid.nodes())
    assert west <= lon.min()
    assert lon.max() <= east
    assert south <= lat.min()
    assert lat.max() <= north


def test_cholla_grid_is_a_few_kilometres():
    document = json.loads((CHOLLA / "cholla_ridge.stb-intermediate.json").read_text())
    grid = grid_over(document)
    width, depth = grid.cols * grid.spacing_m, grid.rows * grid.spacing_m
    assert 1000 < width < 3000
    assert 1000 < depth < 3000


@pytest.mark.parametrize(
    ("document", "spacing", "margin"),
    [
        ({}, 10.0, 0.0),
        ({"centreline": {"samples": [sample(float("nan"), 0)]}}, 10.0, 0.0),
        (DOCUMENT, 0.5, 0.0),
        (DOCUMENT, float("nan"), 0.0),
        (DOCUMENT, 10.0, -1.0),
        (DOCUMENT, 1.0, 1.0e4),
        (DOCUMENT, 10.0, 1.0e300),
    ],
)
def test_refuses_empty_tracks_bad_settings_and_huge_grids(document, spacing, margin):
    with pytest.raises(AreaError):
        grid_over(document, spacing, margin)


def test_node_limit_is_a_real_bound():
    assert np.sqrt(MAX_GRID_NODES) * 10.0 > 10_000  # a 10 km square at 10 m still fits
