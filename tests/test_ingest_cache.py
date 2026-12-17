"""Artefact files and the input-hash cache (T-23; FR-20, NFR-12)."""

import json
import os

import numpy as np
import pytest

from stb_plus.ingest import (
    ArtefactCache,
    ArtefactError,
    GeoFrame,
    Grid,
    SourceInfo,
    TerrainArtefact,
    ingest_request,
    input_hash,
    read_artefact,
    write_artefact,
)
from stb_plus.ingest.artefact import HEIGHTS_FILE, LAND_COVER_FILE, MANIFEST
from stb_plus.ingest.cache import TEMP_PREFIX

FRAME = GeoFrame(34.9, -117.85, 0.0)
GRID = Grid((-20.0, -10.0), 10.0, 4, 3)
SOURCE = SourceInfo("demo", "Demo heights", "CC0", "Demo contributors")


def artefact(key="k", grid=GRID):
    heights = np.arange(grid.rows * grid.cols, dtype=np.float32).reshape(grid.rows, grid.cols)
    land = (heights % 7).astype(np.uint8)
    return TerrainArtefact(key, FRAME, grid, heights + 0.1, land, {0: "bare", 1: "tree"}, (SOURCE,))


def test_artefact_round_trips_bit_for_bit(tmp_path):
    original = artefact()
    write_artefact(original, tmp_path / "a")
    back = read_artefact(tmp_path / "a")
    assert back.heights.tobytes() == original.heights.tobytes()
    assert np.array_equal(back.land_cover, original.land_cover)
    assert (back.frame, back.grid, back.sources) == (FRAME, GRID, (SOURCE,))
    assert back.classes == {0: "bare", 1: "tree"}
    manifest = json.loads((tmp_path / "a" / MANIFEST).read_text())
    assert manifest["grid"] == GRID.to_json()
    assert manifest["heights"]["file"] == HEIGHTS_FILE


def test_write_refuses_layers_off_the_grid(tmp_path):
    bad = artefact(grid=GRID)
    bad = TerrainArtefact(**{**bad.__dict__, "heights": np.zeros((2, 2), np.float32)})
    with pytest.raises(ArtefactError):
        write_artefact(bad, tmp_path)


def damage(folder, how):
    manifest = json.loads((folder / MANIFEST).read_text())
    if how == "version":
        manifest["version"] = 99
    elif how == "grid":
        manifest["grid"]["cols"] = 10**9
    elif how == "nan":
        manifest["grid"]["spacingM"] = 1e400
    elif how == "keys":
        del manifest["anchor"]
    elif how == "short":
        (folder / LAND_COVER_FILE).write_bytes(b"\0")
    elif how == "gone":
        (folder / HEIGHTS_FILE).unlink()
    elif how == "json":
        (folder / MANIFEST).write_text("{")
        return
    (folder / MANIFEST).write_text(json.dumps(manifest))


@pytest.mark.parametrize("how", ["version", "grid", "nan", "keys", "short", "gone", "json"])
def test_read_refuses_damaged_folders(tmp_path, how):
    write_artefact(artefact(), tmp_path)
    damage(tmp_path, how)
    with pytest.raises(ArtefactError):
        read_artefact(tmp_path)


def test_hash_is_stable_and_sees_every_input():
    base = ingest_request(FRAME, GRID, ["a-v1"])
    assert input_hash(base) == input_hash(json.loads(json.dumps(base)))
    changed = [
        ingest_request(GeoFrame(34.9, -117.85, 1.0), GRID, ["a-v1"]),
        ingest_request(FRAME, Grid((-20.0, -10.0), 10.0, 5, 3), ["a-v1"]),
        ingest_request(FRAME, GRID, ["a-v2"]),
    ]
    assert len({input_hash(base), *(input_hash(request) for request in changed)}) == 4
    with pytest.raises(ValueError, match="JSON compliant"):
        input_hash({"x": float("nan")})


def test_cache_stores_and_finds_by_key(tmp_path):
    cache = ArtefactCache(tmp_path / "cache")
    assert cache.load("abc") is None
    folder = cache.store(artefact("abc"))
    assert folder.name == "abc"
    assert cache.load("abc").heights.tobytes() == artefact("abc").heights.tobytes()
    # Storing again replaces the entry, and leaves no partial folder behind.
    cache.store(artefact("abc"))
    assert [path.name for path in (tmp_path / "cache").iterdir()] == ["abc"]


def test_cache_misses_on_damage_or_a_mismatched_hash(tmp_path):
    cache = ArtefactCache(tmp_path)
    cache.store(artefact("abc"))
    (tmp_path / "abc" / HEIGHTS_FILE).write_bytes(b"")
    assert cache.load("abc") is None
    write_artefact(artefact("other"), tmp_path / "def")
    assert cache.load("def") is None


def test_prune_keeps_the_newest_and_skips_partials(tmp_path):
    cache = ArtefactCache(tmp_path)
    assert cache.prune() == []
    for age, key in enumerate(["old", "mid", "new"]):
        folder = cache.store(artefact(key))
        os.utime(folder, (1000 + age, 1000 + age))
    (tmp_path / f"{TEMP_PREFIX}x").mkdir()
    removed = cache.prune(keep=2)
    assert [path.name for path in removed] == ["old"]
    assert sorted(path.name for path in tmp_path.iterdir()) == [f"{TEMP_PREFIX}x", "mid", "new"]
