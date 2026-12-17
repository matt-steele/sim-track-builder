"""Ingesting open data for real-world tracks: heights and land cover round the track (FR-18).

Public entry point of the `ingest` category; no Blender dependency. Network reads go
through one `Fetcher` (with an offline `FakeFetcher` for tests), and artefacts are
cached by an input hash (FR-20).
"""

from stb_plus.ingest.area import (
    DEFAULT_MARGIN_M,
    DEFAULT_SPACING_M,
    AreaError,
    Grid,
    grid_over,
    track_points,
)
from stb_plus.ingest.artefact import (
    ArtefactError,
    SourceInfo,
    TerrainArtefact,
    read_artefact,
    write_artefact,
)
from stb_plus.ingest.cache import ArtefactCache, ingest_request, input_hash
from stb_plus.ingest.cog import Cog, open_cog
from stb_plus.ingest.dem import COPERNICUS_DEM, Heights, copernicus_url, heights_on
from stb_plus.ingest.fetch import FakeFetcher, Fetcher, FetchError, FetchRefusedError, HttpFetcher
from stb_plus.ingest.geo import GeoError, GeoFrame, frame_of, plan_to_true
from stb_plus.ingest.landcover import (
    CLASSES,
    ESA_WORLDCOVER,
    LandCover,
    land_cover_on,
    worldcover_url,
)
from stb_plus.ingest.sample import Sampled, TiledSource, fill_gaps, sample_source
from stb_plus.ingest.stage import IngestOptions, IngestResult, run_ingest, summary
from stb_plus.ingest.tiff import TiffInfo, read_info

__all__ = [
    "CLASSES",
    "COPERNICUS_DEM",
    "DEFAULT_MARGIN_M",
    "DEFAULT_SPACING_M",
    "ESA_WORLDCOVER",
    "AreaError",
    "ArtefactCache",
    "ArtefactError",
    "Cog",
    "FakeFetcher",
    "FetchError",
    "FetchRefusedError",
    "Fetcher",
    "GeoError",
    "GeoFrame",
    "Grid",
    "Heights",
    "HttpFetcher",
    "IngestOptions",
    "IngestResult",
    "LandCover",
    "Sampled",
    "SourceInfo",
    "TerrainArtefact",
    "TiffInfo",
    "TiledSource",
    "copernicus_url",
    "fill_gaps",
    "frame_of",
    "grid_over",
    "heights_on",
    "ingest_request",
    "input_hash",
    "land_cover_on",
    "open_cog",
    "plan_to_true",
    "read_artefact",
    "read_info",
    "run_ingest",
    "sample_source",
    "summary",
    "track_points",
    "worldcover_url",
    "write_artefact",
]
