"""The ingest stage end to end (T-25; FR-18, FR-20), offline through the fake fetcher."""

import numpy as np
import pytest

from ingest_tiles import dem_plane, fake_sources
from stb_plus.ingest import (
    ArtefactCache,
    FakeFetcher,
    GeoError,
    IngestOptions,
    read_artefact,
    run_ingest,
    summary,
)


def document(lat=34.5, lon=-117.5):
    samples = [{"p": [x, 0.0, z]} for x, z in ((-200, 0), (0, -150), (200, 100))]
    return {
        "meta": {"geo": {"latitudeDeg": lat, "longitudeDeg": lon}},
        "centreline": {"samples": samples},
    }


OPTIONS = IngestOptions(spacing_m=50.0, margin_m=100.0)


def test_fetches_then_reuses_the_cached_artefact(tmp_path):
    cache, fake = ArtefactCache(tmp_path), fake_sources()
    first = run_ingest(document(), cache, fake, OPTIONS)
    assert not first.cached
    assert first.notes == ()
    grid = first.artefact.grid
    assert first.artefact.heights.shape == (grid.rows, grid.cols)
    lon, lat = first.artefact.frame.to_lonlat(*grid.nodes())
    assert first.artefact.heights == pytest.approx(dem_plane(lon, lat), abs=0.05)
    assert set(np.unique(first.artefact.land_cover)) <= {10, 60}
    assert read_artefact(first.folder).input_hash == first.folder.name
    # Same inputs: no network at all the second time.
    offline = FakeFetcher({})
    second = run_ingest(document(), cache, offline, OPTIONS)
    assert second.cached
    assert offline.reads == []
    assert second.artefact.heights.tobytes() == first.artefact.heights.tobytes()


def test_changed_inputs_make_a_new_entry_and_the_cache_stays_bounded(tmp_path):
    cache = ArtefactCache(tmp_path)
    keep_one = IngestOptions(spacing_m=50.0, margin_m=100.0, keep=1)
    first = run_ingest(document(), cache, fake_sources(), keep_one)
    second = run_ingest(document(lon=-117.4), cache, fake_sources(), keep_one)
    assert first.folder != second.folder
    assert [path.name for path in tmp_path.iterdir()] == [second.folder.name]


def test_missing_tiles_and_gaps_are_noted(tmp_path):
    result = run_ingest(document(), ArtefactCache(tmp_path), FakeFetcher({}), OPTIONS)
    assert (result.artefact.heights == 0).all()
    assert any("sea level" in note for note in result.notes)
    assert any("water" in note for note in result.notes)


def test_summary_names_grid_heights_classes_and_credits(tmp_path):
    result = run_ingest(document(), ArtefactCache(tmp_path), fake_sources(), OPTIONS)
    text = "\n".join(summary(result))
    assert text.startswith("fetched: ")
    assert "heights: " in text
    assert "100.0% tree cover" in text
    assert "credit: Copernicus DEM GLO-30" in text
    assert "credit: ESA WorldCover" in text


def test_summary_lists_notes_and_unnamed_classes(tmp_path):
    result = run_ingest(document(), ArtefactCache(tmp_path), FakeFetcher({}), OPTIONS)
    text = "\n".join(summary(result))
    assert "note: no such tile" in text


def test_a_document_without_a_place_is_refused(tmp_path):
    with pytest.raises(GeoError):
        run_ingest({"meta": {}}, ArtefactCache(tmp_path), FakeFetcher({}), OPTIONS)
