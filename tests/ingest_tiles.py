"""Test-only open-data tiles: a small GLO-30 square and WorldCover square, served offline."""

from __future__ import annotations

import numpy as np

from geotiff_builder import Spec, geotiff
from stb_plus.ingest import FakeFetcher, copernicus_url, worldcover_url

DEM_STEP = 0.25
"""Degrees per pixel of the fake DEM square."""
COVER_STEP = 0.25
"""Degrees per pixel of the fake WorldCover square."""


def dem_plane(lon, lat):
    """Heights of the fake DEM: a plane in degrees."""
    return 100.0 * (lon + 118.0) + 1000.0 * (lat - 34.0)


def dem_square(lat0, lon0):
    """A point-registered 1-degree DEM square of `dem_plane`, 5 x 5 pixels, float predictor."""
    lons = lon0 + DEM_STEP * np.arange(5)
    lats = lat0 + 1 - DEM_STEP * np.arange(5)
    values = dem_plane(lons[None, :], lats[:, None]).astype("<f4")
    spec = Spec(values, tile=(4, 4), predictor=3, origin=(lon0, lat0 + 1), point=True)
    spec.scale = (DEM_STEP, DEM_STEP)
    return geotiff(spec)


def cover_square(lat0, lon0, west_class=60, east_class=10):
    """A 3-degree land-cover square: `west_class` west of its middle, `east_class` east."""
    values = np.full((12, 12), west_class, "u1")
    values[:, 6:] = east_class
    spec = Spec(values, tile=(8, 8), origin=(lon0, lat0 + 3), nodata="0")
    spec.scale = (COVER_STEP, COVER_STEP)
    return geotiff(spec)


def fake_sources():
    """A fetcher serving the DEM square N34W118 and the WorldCover square N33W120."""
    return FakeFetcher(
        {
            copernicus_url(34, -118): dem_square(34, -118),
            worldcover_url(33, -120): cover_square(33, -120),
        }
    )
