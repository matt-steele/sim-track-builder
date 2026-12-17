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
from stb_plus.ingest.fetch import FakeFetcher, Fetcher, FetchError, FetchRefusedError, HttpFetcher
from stb_plus.ingest.geo import GeoError, GeoFrame, frame_of, plan_to_true

__all__ = [
    "DEFAULT_MARGIN_M",
    "DEFAULT_SPACING_M",
    "AreaError",
    "ArtefactCache",
    "ArtefactError",
    "FakeFetcher",
    "FetchError",
    "FetchRefusedError",
    "Fetcher",
    "GeoError",
    "GeoFrame",
    "Grid",
    "HttpFetcher",
    "SourceInfo",
    "TerrainArtefact",
    "frame_of",
    "grid_over",
    "ingest_request",
    "input_hash",
    "plan_to_true",
    "read_artefact",
    "track_points",
    "write_artefact",
]
