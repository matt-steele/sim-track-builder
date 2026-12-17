"""Heights from the Copernicus DEM GLO-30 on the track's grid.

GLO-30 is a global 1 arc-second (about 30 m) surface model, free to use with its
credit line, published on AWS as one cloud-optimised GeoTIFF per degree square
(Registry of Open Data, "Copernicus Digital Elevation Model"). Heights are metres
above the EGM2008 geoid. Squares of open ocean are left out; they read as sea level.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.ingest.area import Grid
from stb_plus.ingest.artefact import SourceInfo
from stb_plus.ingest.fetch import Fetcher
from stb_plus.ingest.geo import GeoFrame
from stb_plus.ingest.sample import TiledSource, fill_gaps, sample_source

COPERNICUS_URL = (
    "https://copernicus-dem-30m.s3.amazonaws.com/"
    "Copernicus_DSM_COG_10_{lat}_00_{lon}_00_DEM/Copernicus_DSM_COG_10_{lat}_00_{lon}_00_DEM.tif"
)
"""Where each GLO-30 square is; `lat` like N34 and `lon` like W118 name its south-west corner."""
SEA_LEVEL_M = 0.0
"""Height of a square the DEM leaves out (open ocean), and of gaps that cannot be filled."""
COPERNICUS_INFO = SourceInfo(
    id="copernicus-dem-glo30",
    name="Copernicus DEM GLO-30",
    licence="Copernicus DEM licence (free of charge, worldwide, with attribution)",
    attribution=(
        "© DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under "
        "COPERNICUS by the European Union and ESA; all rights reserved"
    ),
)
"""The dataset's name, licence and the credit line its licence asks for."""


def copernicus_url(lat: int, lon: int) -> str:
    """The URL of the GLO-30 square whose south-west corner is at `lat`, `lon` degrees."""
    lat_name = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    lon_name = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return COPERNICUS_URL.format(lat=lat_name, lon=lon_name)


COPERNICUS_DEM = TiledSource(
    key="copernicus-dem-glo30-aws-cog",
    info=COPERNICUS_INFO,
    tile_deg=1,
    url_of=copernicus_url,
    missing=SEA_LEVEL_M,
)
"""The GLO-30 tiles on AWS."""


@dataclass(frozen=True)
class Heights:
    """Heights at every node and how they were made.

    Attributes:
        values: (rows, cols) float32 metres above the source's datum.
        tiles_read: the tiles read.
        tiles_missing: tiles the server does not have (taken as sea level).
        gaps_filled: nodes whose pixels said "no data" and were filled from neighbours.

    """

    values: np.ndarray
    tiles_read: tuple[str, ...]
    tiles_missing: tuple[str, ...]
    gaps_filled: int


def heights_on(
    frame: GeoFrame, grid: Grid, fetcher: Fetcher, source: TiledSource = COPERNICUS_DEM
) -> Heights:
    """Heights of `source` at every node of `grid`, interpolated bilinearly, gaps filled."""
    sampled = sample_source(source, frame, grid, fetcher)
    filled, gaps = fill_gaps(sampled.values, source.missing)
    return Heights(filled.astype(np.float32), sampled.tiles_read, sampled.tiles_missing, gaps)
