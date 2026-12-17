"""Binary cursor: primitives, bounds and count checks."""

import struct

import pytest

from stb_plus.core.binary import FormatError, Reader


def test_reads_primitives_in_order():
    data = struct.pack("<iBf", -7, 200, 1.5) + struct.pack("<i", 3) + b"abc"
    reader = Reader(data)
    assert (reader.i32(), reader.u8(), reader.f32(), reader.string()) == (-7, 200, 1.5, "abc")
    assert reader.remaining() == 0


def test_array_reads_and_owns_its_memory():
    reader = Reader(struct.pack("<4f", 1, 2, 3, 4))
    array = reader.array("f4", (2, 2))
    assert array.tolist() == [[1, 2], [3, 4]]
    assert array.flags.owndata


def test_take_refuses_reads_past_the_end_and_negative_sizes():
    reader = Reader(b"ab")
    with pytest.raises(FormatError):
        reader.take(3)
    with pytest.raises(FormatError):
        reader.take(-1)


def test_count_refuses_values_outside_the_range():
    with pytest.raises(FormatError, match="out of range"):
        Reader(struct.pack("<i", -1)).count(10)
    with pytest.raises(FormatError, match="out of range"):
        Reader(struct.pack("<i", 11)).count(10)
    assert Reader(struct.pack("<i", 10)).count(10) == 10
