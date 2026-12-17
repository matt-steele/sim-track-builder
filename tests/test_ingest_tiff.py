"""GeoTIFF header reader (T-24; FR-18, NFR-12): layouts, map position, every refusal."""

import struct

import numpy as np
import pytest

from geotiff_builder import Spec, geotiff
from stb_plus.core import FormatError
from stb_plus.ingest.tiff import MAX_ENTRIES, read_info


def reader(data):
    return lambda offset, length: data[offset : offset + length]


def info_of(spec):
    return read_info(reader(geotiff(spec)))


@pytest.mark.parametrize("dtype", ["u1", "<u2", "<i2", "<f4"])
def test_reads_layout_of_each_sample_type(dtype):
    values = np.arange(30).reshape(5, 6).astype(dtype)
    info = info_of(Spec(values, tile=(4, 4), predictor=1, nodata="0"))
    assert (info.width, info.height, info.tile_width, info.tile_height) == (6, 5, 4, 4)
    assert info.dtype == np.dtype(dtype)
    assert info.compression == "deflate"
    assert info.tiles_across == 2
    assert len(info.offsets) == 4
    assert info.nodata == 0.0


def test_area_pixels_have_their_centre_half_a_pixel_in():
    info = info_of(Spec(np.zeros((4, 4), "u1"), origin=(-120.0, 36.0), scale=(0.5, 0.25)))
    assert info.origin == pytest.approx((-119.75, 35.875))
    assert info.scale == (0.5, 0.25)
    assert info.nodata is None


def test_point_pixels_sit_on_the_tie_point():
    info = info_of(Spec(np.zeros((4, 4), "<f4"), origin=(-118.0, 35.0), point=True))
    assert info.origin == (-118.0, 35.0)


def test_uncompressed_is_accepted():
    assert info_of(Spec(np.zeros((4, 4), "u1"), compression=1)).compression == "none"


@pytest.mark.parametrize(
    "spec",
    [
        Spec(np.zeros((4, 4), "u1"), model=1),
        Spec(np.zeros((4, 4), "u1"), epsg=32611),
        Spec(np.zeros((4, 4), "u1"), scale=(0.0, 0.1)),
        Spec(np.zeros((4, 4), "u1"), compression=5),
        Spec(np.zeros((4, 4), "u1"), predictor=4),
        Spec(np.zeros((4, 4), "u1"), tile=(8192, 8192)),
        Spec(np.zeros((4, 4), "<f8".replace("f8", "f4")).astype("<f4"), predictor=7),
    ],
)
def test_refuses_what_it_does_not_read(spec):
    with pytest.raises(FormatError):
        info_of(spec)


def patch(data, tag, value):
    """Rewrites the inline value of `tag`'s entry."""
    count = struct.unpack("<H", data[8:10])[0]
    for index in range(count):
        at = 10 + 12 * index
        if struct.unpack("<H", data[at : at + 2])[0] == tag:
            return data[: at + 8] + struct.pack("<I", value) + data[at + 12 :]
    raise AssertionError(tag)


@pytest.mark.parametrize(
    ("tag", "value"),
    [(256, 0), (257, 10**7), (277, 3), (258, 64), (284, 2)],
)
def test_refuses_bad_sizes_and_bands(tag, value):
    data = geotiff(Spec(np.zeros((4, 4), "u1")))
    with pytest.raises(FormatError):
        read_info(reader(patch(data, tag, value)))


def test_refuses_a_tile_count_that_does_not_match():
    data = geotiff(Spec(np.zeros((8, 8), "u1")))
    with pytest.raises(FormatError, match="tiles"):
        read_info(reader(patch(data, 256, 12)))


def test_refuses_missing_required_tags():
    data = bytearray(geotiff(Spec(np.zeros((4, 4), "u1"))))
    data[10:12] = struct.pack("<H", 999)  # first entry (width) becomes an unknown tag
    with pytest.raises(FormatError, match="width"):
        read_info(reader(bytes(data)))


def test_refuses_big_endian_bigtiff_and_long_directories():
    data = geotiff(Spec(np.zeros((4, 4), "u1")))
    with pytest.raises(FormatError):
        read_info(reader(b"MM" + data[2:]))
    with pytest.raises(FormatError, match="version 43"):
        read_info(reader(data[:2] + struct.pack("<H", 43) + data[4:]))
    with pytest.raises(FormatError, match="entries"):
        read_info(reader(data[:8] + struct.pack("<H", MAX_ENTRIES + 1) + data[10:]))


def test_refuses_unknown_field_types_and_huge_fields():
    data = geotiff(Spec(np.zeros((4, 4), "u1")))
    bad_type = data[:12] + struct.pack("<H", 13) + data[14:]
    with pytest.raises(FormatError, match="type"):
        read_info(reader(bad_type))
    huge = data[:14] + struct.pack("<I", 10**7) + data[18:]
    with pytest.raises(FormatError, match="too large"):
        read_info(reader(huge))


def test_every_truncated_prefix_fails_cleanly():
    data = geotiff(Spec(np.arange(64, dtype="<f4").reshape(8, 8), predictor=3, nodata="-9999"))
    header_end = struct.unpack("<I", data[4:8])[0] + 2 + 12 * 16 + 4 + 200
    for length in range(header_end):
        try:
            read_info(reader(data[:length]))
        except FormatError:
            continue
