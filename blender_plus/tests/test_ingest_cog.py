"""COG tiles over the network door (T-24; FR-18, NFR-12): windows, predictors, damage."""

import zlib

import numpy as np
import pytest

from geotiff_builder import Spec, geotiff
from stb_plus.core import FormatError
from stb_plus.ingest import FakeFetcher, FetchError
from stb_plus.ingest import cog as cog_module
from stb_plus.ingest.cog import decode_tile, open_cog
from stb_plus.ingest.tiff import read_info

URL = "https://tiles.example/t.tif"


def opened(spec):
    fake = FakeFetcher({URL: geotiff(spec)})
    return open_cog(fake, URL), fake


CASES = [
    ("u1", 1, 8),
    ("u1", 2, 8),
    ("<u2", 2, 1),
    ("<i2", 2, 8),
    ("<f4", 1, 8),
    ("<f4", 3, 8),
]


@pytest.mark.parametrize(("dtype", "predictor", "compression"), CASES)
def test_windows_across_tiles_match_the_image(dtype, predictor, compression):
    rng = np.random.default_rng(7)
    values = (rng.random((11, 13)) * 200 - (50 if dtype in ("<i2", "<f4") else 0)).astype(dtype)
    cog, _ = opened(Spec(values, tile=(4, 4), predictor=predictor, compression=compression))
    assert np.array_equal(cog.window((0, 11), (0, 13)), values)
    assert np.array_equal(cog.window((3, 9), (2, 12)), values[3:9, 2:12])


def test_reads_only_the_tiles_a_window_crosses():
    cog, fake = opened(Spec(np.arange(256, dtype="u1").reshape(16, 16), tile=(4, 4)))
    fake.reads.clear()
    cog.window((5, 7), (5, 7))
    assert len(fake.reads) == 1


def test_missing_file_is_none():
    assert open_cog(FakeFetcher({}), URL) is None


def test_header_fields_past_the_first_read_are_fetched(monkeypatch):
    monkeypatch.setattr(cog_module, "HEADER_BYTES", 40)
    values = np.arange(64, dtype="<f4").reshape(8, 8)
    cog, fake = opened(Spec(values, tile=(4, 4)))
    assert len(fake.reads) > 1
    assert np.array_equal(cog.window((0, 8), (0, 8)), values)


def test_empty_tiles_read_as_nodata_or_zero():
    values = np.full((8, 8), 5, "u1")
    cog, _ = opened(Spec(values, tile=(4, 4), empty_tiles=(1,), nodata="9"))
    window = cog.window((0, 4), (0, 8))
    assert (window[:, :4] == 5).all()
    assert (window[:, 4:] == 9).all()
    cog, _ = opened(Spec(values, tile=(4, 4), empty_tiles=(0,)))
    assert (cog.tile(0, 0) == 0).all()


def test_window_outside_or_too_large_is_refused(monkeypatch):
    cog, _ = opened(Spec(np.zeros((8, 8), "u1")))
    with pytest.raises(FormatError, match="outside"):
        cog.window((0, 9), (0, 1))
    monkeypatch.setattr(cog_module, "MAX_WINDOW_PX", 3)
    with pytest.raises(FormatError, match="too large"):
        cog.window((0, 2), (0, 2))


def test_oversized_or_short_tiles_are_refused(monkeypatch):
    data = geotiff(Spec(np.zeros((4, 4), "u1"), tile=(4, 4)))
    cog = open_cog(FakeFetcher({URL: data[:-3]}), URL)
    with pytest.raises(FetchError, match="in full"):
        cog.tile(0, 0)
    monkeypatch.setattr(cog_module, "MAX_TILE_BYTES", 1)
    with pytest.raises(FormatError, match="too large"):
        open_cog(FakeFetcher({URL: data}), URL).tile(0, 0)


def test_damaged_and_wrong_sized_tiles_are_refused():
    data = geotiff(Spec(np.zeros((4, 4), "u1"), tile=(4, 4)))
    info = read_info(lambda offset, length: data[offset : offset + length])
    with pytest.raises(FormatError, match="damaged"):
        decode_tile(b"not deflate", info)
    with pytest.raises(FormatError, match="expected 16"):
        decode_tile(zlib.compress(bytes(17)), info)
