"""Sampling tiles at grid nodes and Copernicus DEM heights (T-24; FR-18), all offline."""

import numpy as np
import pytest

from geotiff_builder import Spec, geotiff
from stb_plus.ingest import FakeFetcher, GeoFrame, Grid
from stb_plus.ingest.cog import open_cog
from stb_plus.ingest.dem import COPERNICUS_DEM, SEA_LEVEL_M, copernicus_url, heights_on
from stb_plus.ingest.sample import fill_gaps, sample_cog

URL = "https://tiles.example/t.tif"
STEP = 0.25


def plane(lon, lat):
    return 100.0 * lon + 1000.0 * lat


def tile(lat0, lon0, nodata=None, holes=()):
    """A 1-degree point-registered tile of the plane, 5 x 5 pixels."""
    lons = lon0 + STEP * np.arange(5)
    lats = lat0 + 1 - STEP * np.arange(5)
    values = plane(lons[None, :], lats[:, None]).astype("<f4")
    for row, col in holes:
        values[row, col] = float(nodata)
    spec = Spec(values, tile=(4, 4), predictor=3, origin=(lon0, lat0 + 1), scale=(STEP, STEP))
    spec.point, spec.nodata = True, nodata
    return geotiff(spec)


def test_copernicus_urls_name_the_south_west_corner():
    assert copernicus_url(34, -118).endswith(
        "Copernicus_DSM_COG_10_N34_00_W118_00_DEM/Copernicus_DSM_COG_10_N34_00_W118_00_DEM.tif"
    )
    assert "S01_00_E005_00" in copernicus_url(-1, 5)
    assert COPERNICUS_DEM.url_of(0, 0).count("N00_00_E000_00") == 2


def test_bilinear_is_exact_on_a_plane_and_nearest_snaps():
    cog = open_cog(FakeFetcher({URL: tile(34, -118)}), URL)
    lon = np.array([-117.9, -117.33, -117.0, -118.2])
    lat = np.array([34.1, 34.77, 35.0, 34.5])
    got = sample_cog(cog, lon, lat, nearest=False)
    clamped = plane(np.clip(lon, -118, -117), lat)
    assert got == pytest.approx(clamped, abs=1e-2)
    snapped = sample_cog(cog, np.array([-117.9]), np.array([34.1]), nearest=True)
    assert snapped == pytest.approx(plane(-118.0, 34.0), abs=1e-2)


def test_nodata_becomes_nan_then_gets_filled():
    data = tile(34, -118, nodata="-9999", holes=[(2, 2)])
    cog = open_cog(FakeFetcher({URL: data}), URL)
    got = sample_cog(cog, np.array([-117.5]), np.array([34.5]), nearest=True)
    assert np.isnan(got[0])
    nan_tile = tile(34, -118, nodata="nan", holes=[(2, 2)])
    cog = open_cog(FakeFetcher({URL: nan_tile}), URL)
    assert np.isnan(sample_cog(cog, np.array([-117.5]), np.array([34.5]), nearest=True)[0])


def test_fill_gaps_spreads_neighbours_inwards_then_falls_back():
    values = np.array([[1.0, np.nan, 3.0], [np.nan, np.nan, np.nan], [7.0, 8.0, 9.0]])
    filled, gaps = fill_gaps(values, fallback=-1.0)
    assert gaps == 4
    assert not np.isnan(filled).any()
    assert filled[0, 1] == pytest.approx(2.0)
    # The centre's only known neighbour in the first round is the 8 below it.
    assert filled[1, 1] == pytest.approx(8.0)
    empty, gaps = fill_gaps(np.full((2, 2), np.nan), fallback=-1.0)
    assert gaps == 4
    assert (empty == -1.0).all()


def test_heights_cross_tiles_and_missing_tiles_read_as_sea_level():
    files = {copernicus_url(lat, lon): tile(lat, lon) for lat, lon in ((34, -118), (35, -119))}
    files[copernicus_url(34, -119)] = tile(34, -119)
    fake = FakeFetcher(files)
    frame = GeoFrame(35.0, -118.0)
    grid = Grid((-2000.0, -2000.0), 500.0, 9, 9)
    heights = heights_on(frame, grid, fake)
    lon, lat = frame.to_lonlat(*grid.nodes())
    expected = np.where((lat >= 35) & (lon >= -118), SEA_LEVEL_M, plane(lon, lat))
    assert heights.values.dtype == np.float32
    assert heights.values == pytest.approx(expected, abs=0.05)
    assert len(heights.tiles_read) == 3
    assert heights.tiles_missing == (copernicus_url(35, -118),)
    assert heights.gaps_filled == 0
