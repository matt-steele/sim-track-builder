"""Caching ingest artefacts by an input hash (FR-20).

An artefact's key hashes everything that decides its contents: the place and turn,
the grid, the sources (with their versions) and this stage's own version. The same
inputs therefore find the earlier artefact without touching the network, and any
change to them makes a new one. The cache keeps a bounded number of entries.
"""

from __future__ import annotations

import hashlib
import json
import os
import shutil
from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from stb_plus.ingest.area import Grid
from stb_plus.ingest.artefact import ArtefactError, TerrainArtefact, read_artefact, write_artefact
from stb_plus.ingest.geo import GeoFrame

STAGE_VERSION = 1
"""Bumped whenever a change to this stage would change an artefact made from the same inputs."""
DEFAULT_KEEP = 8
"""Entries kept by `prune` unless told otherwise."""
TEMP_PREFIX = ".partial-"
"""Prefix of a folder still being written; never read as an entry."""


def ingest_request(frame: GeoFrame, grid: Grid, sources: Sequence[str]) -> dict[str, Any]:
    """Everything that decides an artefact's contents, as plain JSON.

    `sources` are the dataset ids with versions (e.g. `esa-worldcover-2021-v200`).
    """
    return {
        "stageVersion": STAGE_VERSION,
        "anchor": [frame.latitude_deg, frame.longitude_deg, frame.north_deg],
        "grid": grid.to_json(),
        "sources": list(sources),
    }


def input_hash(request: dict[str, Any]) -> str:
    """The hex SHA-256 of `request` written as canonical JSON (sorted keys, no spaces).

    Python writes floats with the shortest text that reads back exactly, so equal
    numbers always hash alike. Raises ValueError for NaN or infinity.
    """
    text = json.dumps(request, sort_keys=True, separators=(",", ":"), allow_nan=False)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


@dataclass(frozen=True)
class ArtefactCache:
    """A folder of artefacts, one subfolder per input hash.

    Attributes:
        root: the cache folder; created on first store.

    """

    root: Path

    def load(self, key: str) -> TerrainArtefact | None:
        """The artefact stored under `key`, or None when there is none or it is damaged."""
        folder = self.root / key
        if not folder.is_dir():
            return None
        try:
            artefact = read_artefact(folder)
        except ArtefactError:
            # why: a damaged entry is rebuilt rather than failing the build.
            return None
        return artefact if artefact.input_hash == key else None

    def store(self, artefact: TerrainArtefact) -> Path:
        """Writes `artefact` under its input hash and returns the folder.

        The files are written to a temporary folder and renamed into place, so a
        crash or a second build at the same time never leaves a half-written entry.
        """
        # Step 1: write beside the final place, under a name `load` ignores.
        self.root.mkdir(parents=True, exist_ok=True)
        final = self.root / artefact.input_hash
        partial = self.root / f"{TEMP_PREFIX}{artefact.input_hash}-{os.getpid()}"
        shutil.rmtree(partial, ignore_errors=True)
        write_artefact(artefact, partial)
        # Step 2: swap it in; an older copy of the same entry is replaced.
        shutil.rmtree(final, ignore_errors=True)
        partial.rename(final)
        return final

    def prune(self, keep: int = DEFAULT_KEEP) -> list[Path]:
        """Removes all but the `keep` most recently written entries; returns those removed."""
        if not self.root.is_dir():
            return []
        entries = [
            path
            for path in self.root.iterdir()
            if path.is_dir() and not path.name.startswith(TEMP_PREFIX)
        ]
        entries.sort(key=lambda path: path.stat().st_mtime, reverse=True)
        removed = entries[max(keep, 0) :]
        for path in removed:
            shutil.rmtree(path, ignore_errors=True)
        return removed
