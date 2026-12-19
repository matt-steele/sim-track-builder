"""The terrain and road grid in every fixture's handoff fit the files the manifest names."""

from __future__ import annotations

import struct
from pathlib import Path

import numpy as np
import pytest

from test_stbg_handoff import PACKAGES, _built


@pytest.mark.parametrize("package", PACKAGES, ids=lambda path: path.stem)
def test_every_fixture_gets_a_terrain_and_a_road_grid_that_fit_their_files(package: Path) -> None:
    """The terrain's maps and the road grid have the sizes the manifest names (STBG-10)."""
    _, handoff = _built(package)
    document, files = handoff.document, handoff.files
    terrain, road = document["terrain"], document["road_surface"]
    assert files[terrain["height"]][:4] == b"v/1\x01"
    assert len(terrain["materials"]) <= 32
    picture = files[terrain["material_map"]]
    assert struct.unpack(">II", picture[16:24]) == tuple(terrain["size"])
    cells = road["columns"] * road["rows"]
    data = files[road["file"]]
    assert len(data) == 16 + 5 * cells
    assert struct.unpack_from("<4sHHII", data, 0) == (b"STBR", 0, 1, road["columns"], road["rows"])
    surfaces = np.frombuffer(data, np.uint8, cells, 16 + 4 * cells)
    known = len(document["surfaces"])
    assert ((surfaces < known) | (surfaces == 255)).all()
    assert (surfaces < known).any()
    assert (
        road["across_min_m"]
        <= 0.0
        <= road["across_min_m"] + road["across_spacing_m"] * road["rows"]
    )
