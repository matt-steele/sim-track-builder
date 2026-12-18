"""Land-cover classes from ESA WorldCover on the track's grid.

WorldCover 2021 (v200) maps the world's land at 10 m into eleven classes, from
Sentinel-1 and Sentinel-2 data, under CC BY 4.0. It is published on AWS as one
cloud-optimised GeoTIFF per 3-degree square. Classes keep WorldCover's own codes, so
the artefact needs no translation table; squares the server does not have are open
sea and read as water, and pixels with no data keep code 0.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.ingest.area import Grid
from stb_plus.ingest.artefact import SourceInfo
from stb_plus.ingest.fetch import Fetcher
from stb_plus.ingest.geo import GeoFrame
from stb_plus.ingest.sample import TiledSource, sample_source

WORLDCOVER_URL = (
    "https://esa-worldcover.s3.eu-central-1.amazonaws.com/v200/2021/map/"
    "ESA_WorldCover_10m_2021_v200_{lat}{lon}_Map.tif"
)
"""Where each square is; `lat` like N33 and `lon` like W120 name its south-west corner."""
TILE_DEG = 3
"""Size of one WorldCover square, degrees."""
NO_DATA = 0
"""Class code of a node with no data."""
WATER = 80
"""Class code of permanent water; squares the server lacks are open sea."""
CLASSES = {
    NO_DATA: "no data",
    10: "tree cover",
    20: "shrubland",
    30: "grassland",
    40: "cropland",
    50: "built-up",
    60: "bare or sparse vegetation",
    70: "snow and ice",
    WATER: "permanent water",
    90: "herbaceous wetland",
    95: "mangroves",
    100: "moss and lichen",
}
"""WorldCover's class codes and names (product user manual v2)."""
WORLDCOVER_INFO = SourceInfo(
    id="esa-worldcover-2021",
    name="ESA WorldCover 10 m 2021 v200",
    licence="CC BY 4.0",
    attribution=(
        "© ESA WorldCover project 2021 / Contains modified Copernicus Sentinel data (2021) "
        "processed by ESA WorldCover consortium"
    ),
)
"""The dataset's name, licence and the credit line its licence asks for."""


def worldcover_url(lat: int, lon: int) -> str:
    """The URL of the WorldCover square whose south-west corner is at `lat`, `lon` degrees."""
    lat_name = f"{'N' if lat >= 0 else 'S'}{abs(lat):02d}"
    lon_name = f"{'E' if lon >= 0 else 'W'}{abs(lon):03d}"
    return WORLDCOVER_URL.format(lat=lat_name, lon=lon_name)


ESA_WORLDCOVER = TiledSource(
    key="esa-worldcover-2021-v200",
    info=WORLDCOVER_INFO,
    tile_deg=TILE_DEG,
    url_of=worldcover_url,
    missing=WATER,
    categorical=True,
)
"""The WorldCover squares on AWS."""


@dataclass(frozen=True)
class LandCover:
    """A class code at every node and how it was made.

    Attributes:
        values: (rows, cols) uint8 class codes (see CLASSES).
        tiles_read: the squares read.
        tiles_missing: squares the server does not have (taken as water).
        unknown: nodes whose pixel had no data (code 0).

    """

    values: np.ndarray
    tiles_read: tuple[str, ...]
    tiles_missing: tuple[str, ...]
    unknown: int


def land_cover_on(
    frame: GeoFrame, grid: Grid, fetcher: Fetcher, source: TiledSource = ESA_WORLDCOVER
) -> LandCover:
    """The class of `source` at every node of `grid`, from the nearest pixel."""
    sampled = sample_source(source, frame, grid, fetcher)
    # why: classes cannot be averaged, so "no data" stays its own code.
    codes = np.nan_to_num(sampled.values, nan=NO_DATA).astype(np.uint8)
    unknown = int((codes == NO_DATA).sum())
    return LandCover(codes, sampled.tiles_read, sampled.tiles_missing, unknown)
