"""The ingest stage: from a document to a cached artefact of heights and land cover.

The stage places the track (`frame_of`), lays the grid (`grid_over`), hashes its
inputs, and returns the cached artefact when one exists. Otherwise it reads both
sources through the fetcher, stores the artefact and prunes the cache.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.ingest.area import DEFAULT_MARGIN_M, DEFAULT_SPACING_M, grid_over
from stb_plus.ingest.artefact import TerrainArtefact
from stb_plus.ingest.cache import DEFAULT_KEEP, ArtefactCache, ingest_request, input_hash
from stb_plus.ingest.dem import COPERNICUS_DEM, heights_on
from stb_plus.ingest.fetch import Fetcher
from stb_plus.ingest.geo import frame_of
from stb_plus.ingest.landcover import CLASSES, ESA_WORLDCOVER, land_cover_on
from stb_plus.ingest.sample import TiledSource


@dataclass(frozen=True)
class IngestOptions:
    """Settings of one ingest run.

    Attributes:
        spacing_m: grid spacing, metres.
        margin_m: ground kept round the track, metres.
        heights: the elevation source.
        land_cover: the land-cover source.
        keep: cache entries kept after storing a new one.

    """

    spacing_m: float = DEFAULT_SPACING_M
    margin_m: float = DEFAULT_MARGIN_M
    heights: TiledSource = COPERNICUS_DEM
    land_cover: TiledSource = ESA_WORLDCOVER
    keep: int = DEFAULT_KEEP


@dataclass(frozen=True)
class IngestResult:
    """What the stage produced.

    Attributes:
        artefact: heights and land cover on the grid.
        folder: where the artefact is in the cache.
        cached: True when it was found in the cache and nothing was fetched.
        notes: what is worth telling the user (missing tiles, filled gaps).

    """

    artefact: TerrainArtefact
    folder: Path
    cached: bool
    notes: tuple[str, ...] = ()


def run_ingest(
    document: Mapping[str, Any],
    cache: ArtefactCache,
    fetcher: Fetcher,
    options: IngestOptions | None = None,
) -> IngestResult:
    """Runs the stage for `document`; see the module docstring.

    Raises GeoError or AreaError for a document with no place or extent, FetchError
    when a source cannot be read, and FormatError for a source file it cannot decode.
    """
    # Step 1: place, grid and the key that names the result.
    options = options or IngestOptions()
    frame = frame_of(document)
    grid = grid_over(document, options.spacing_m, options.margin_m)
    sources = (options.heights, options.land_cover)
    key = input_hash(ingest_request(frame, grid, [source.key for source in sources]))
    found = cache.load(key)
    if found is not None:
        return IngestResult(found, cache.root / key, cached=True)
    # Step 2: read both sources over the grid.
    heights = heights_on(frame, grid, fetcher, options.heights)
    cover = land_cover_on(frame, grid, fetcher, options.land_cover)
    artefact = TerrainArtefact(
        key, frame, grid, heights.values, cover.values, CLASSES, tuple(s.info for s in sources)
    )
    # Step 3: store, keep the cache bounded, and say what was unusual.
    folder = cache.store(artefact)
    cache.prune(options.keep)
    notes = tuple(f"no such tile (taken as sea level): {url}" for url in heights.tiles_missing)
    notes += tuple(f"no such tile (taken as water): {url}" for url in cover.tiles_missing)
    if heights.gaps_filled:
        notes += (f"{heights.gaps_filled} nodes had no height and were filled from neighbours",)
    if cover.unknown:
        notes += (f"{cover.unknown} nodes have no land-cover class",)
    return IngestResult(artefact, folder, cached=False, notes=notes)


def summary(result: IngestResult) -> list[str]:
    """Lines describing `result` for a person: grid, heights, classes, credits."""
    artefact = result.artefact
    grid, heights = artefact.grid, artefact.heights
    lines = [
        f"{'cached' if result.cached else 'fetched'}: {result.folder}",
        f"grid: {grid.cols} x {grid.rows} nodes at {grid.spacing_m:g} m from {grid.origin_m}",
        f"heights: {float(heights.min()):.1f} to {float(heights.max()):.1f} m",
    ]
    codes, counts = np.unique(artefact.land_cover, return_counts=True)
    for code, count in sorted(zip(codes, counts, strict=True), key=lambda pair: -pair[1]):
        name = artefact.classes.get(int(code), f"class {code}")
        lines.append(f"  {100.0 * count / heights.size:5.1f}% {name}")
    lines += [f"note: {note}" for note in result.notes]
    lines += [f"credit: {source.name}: {source.attribution}" for source in artefact.sources]
    return lines
