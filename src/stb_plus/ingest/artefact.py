"""The ingest stage's output: heights and land-cover classes on the track's grid.

On disk it is a folder of three files, mirroring the document's heightmap sidecar:

    ingest.json          what the grids are, where they came from, and the input hash
    heights_f32le.bin    float32 little-endian heights, metres, row by row from the south-west node
    landcover_u8.bin     one class code per node, same order

Reading treats the folder as untrusted: the format and version are checked, and each
file's length must match the grid before anything is shaped.
"""

from __future__ import annotations

import json
import math
from collections.abc import Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus.ingest.area import MAX_GRID_NODES, Grid
from stb_plus.ingest.geo import GeoFrame

FORMAT = "stb-plus-ingest"
"""Value of `format` in every manifest."""
VERSION = 1
"""Manifest layout version; a reader refuses any other."""
MANIFEST = "ingest.json"
"""Manifest file name."""
HEIGHTS_FILE = "heights_f32le.bin"
"""Heights file name."""
LAND_COVER_FILE = "landcover_u8.bin"
"""Land-cover file name."""
HEIGHT_DTYPE = np.dtype("<f4")
"""Stored height type."""
CLASS_DTYPE = np.dtype("u1")
"""Stored class type."""


class ArtefactError(ValueError):
    """An artefact folder is missing a part or does not match its manifest."""


@dataclass(frozen=True)
class SourceInfo:
    """One open dataset an artefact was made from.

    Attributes:
        id: short stable id, e.g. `copernicus-dem-glo30`.
        name: the dataset's published name.
        licence: the licence it is used under.
        attribution: the credit line its licence asks for.

    """

    id: str
    name: str
    licence: str
    attribution: str

    def to_json(self) -> dict[str, str]:
        """The source as manifest JSON."""
        return {
            "id": self.id,
            "name": self.name,
            "licence": self.licence,
            "attribution": self.attribution,
        }


@dataclass(frozen=True)
class TerrainArtefact:
    """Heights and land cover over a grid, with where they came from.

    Attributes:
        input_hash: hash of everything the artefact was made from (see `cache`).
        frame: the track's place and turn.
        grid: the nodes, on the plan.
        heights: (rows, cols) float32 metres above the height source's datum.
        land_cover: (rows, cols) uint8 class codes.
        classes: name of each class code used.
        sources: the datasets read.

    """

    input_hash: str
    frame: GeoFrame
    grid: Grid
    heights: np.ndarray
    land_cover: np.ndarray
    classes: Mapping[int, str]
    sources: tuple[SourceInfo, ...]

    def manifest(self) -> dict[str, Any]:
        """The manifest JSON for this artefact."""
        return {
            "format": FORMAT,
            "version": VERSION,
            "inputHash": self.input_hash,
            "anchor": {
                "latitudeDeg": self.frame.latitude_deg,
                "longitudeDeg": self.frame.longitude_deg,
                "northDeg": self.frame.north_deg,
            },
            "grid": self.grid.to_json(),
            "heights": {"file": HEIGHTS_FILE},
            "landCover": {
                "file": LAND_COVER_FILE,
                "classes": {str(code): name for code, name in sorted(self.classes.items())},
            },
            "sources": [source.to_json() for source in self.sources],
        }


def write_artefact(artefact: TerrainArtefact, folder: Path) -> None:
    """Writes `artefact` into `folder` (created if needed), replacing its three files."""
    shape = (artefact.grid.rows, artefact.grid.cols)
    if artefact.heights.shape != shape or artefact.land_cover.shape != shape:
        raise ArtefactError(f"layers do not match the {shape[0]} x {shape[1]} grid")
    folder.mkdir(parents=True, exist_ok=True)
    (folder / HEIGHTS_FILE).write_bytes(artefact.heights.astype(HEIGHT_DTYPE).tobytes())
    (folder / LAND_COVER_FILE).write_bytes(artefact.land_cover.astype(CLASS_DTYPE).tobytes())
    # why: the manifest goes last, so a folder with a manifest has its layers too.
    manifest = json.dumps(artefact.manifest(), indent=2, allow_nan=False)
    (folder / MANIFEST).write_text(manifest + "\n", encoding="utf-8")


def read_artefact(folder: Path) -> TerrainArtefact:
    """The artefact in `folder`. Raises ArtefactError when it is missing or inconsistent."""
    # Step 1: the manifest, its format and version.
    try:
        manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise ArtefactError(f"{folder}: no readable {MANIFEST}: {error}") from error
    if manifest.get("format") != FORMAT or manifest.get("version") != VERSION:
        raise ArtefactError(f"{folder}: not a {FORMAT} version {VERSION} manifest")
    # Step 2: the parts, each checked as it is read.
    try:
        grid = _grid(manifest["grid"])
        anchor = manifest["anchor"]
        frame = GeoFrame(anchor["latitudeDeg"], anchor["longitudeDeg"], anchor["northDeg"])
        classes = {int(code): str(name) for code, name in manifest["landCover"]["classes"].items()}
        sources = tuple(SourceInfo(**source) for source in manifest["sources"])
        input_hash = str(manifest["inputHash"])
    except (KeyError, TypeError, ValueError) as error:
        raise ArtefactError(f"{folder}: manifest is incomplete: {error}") from error
    # Step 3: the layers, whose lengths must match the grid exactly.
    heights = _layer(folder / HEIGHTS_FILE, HEIGHT_DTYPE, grid)
    land_cover = _layer(folder / LAND_COVER_FILE, CLASS_DTYPE, grid)
    return TerrainArtefact(input_hash, frame, grid, heights, land_cover, classes, sources)


def _grid(fields: Mapping[str, Any]) -> Grid:
    """A Grid from manifest fields, refusing sizes a crafted file could abuse."""
    cols, rows, spacing = int(fields["cols"]), int(fields["rows"]), float(fields["spacingM"])
    east, north = (float(value) for value in fields["originM"])
    if not (0 < cols * rows <= MAX_GRID_NODES and cols > 0 and spacing > 0):
        raise ValueError(f"grid {cols} x {rows} at {spacing} m is out of range")
    if not all(math.isfinite(value) for value in (spacing, east, north)):
        raise ValueError("grid origin or spacing is not finite")
    return Grid((east, north), spacing, cols, rows)


def _layer(path: Path, dtype: np.dtype, grid: Grid) -> np.ndarray:
    """The layer at `path` shaped to `grid`; ArtefactError when its length is wrong."""
    try:
        data = path.read_bytes()
    except OSError as error:
        raise ArtefactError(f"missing layer {path.name}: {error}") from error
    expected = grid.rows * grid.cols * dtype.itemsize
    if len(data) != expected:
        raise ArtefactError(f"{path.name} is {len(data)} bytes, expected {expected}")
    return np.frombuffer(data, dtype=dtype).reshape(grid.rows, grid.cols).copy()
