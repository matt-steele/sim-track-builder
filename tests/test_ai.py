"""AI line reader: points, edge distances, forward vectors and bad input."""

import struct

import pytest

from builders import ai_bytes
from stb_plus.core.ai import read_ai
from stb_plus.core.binary import FormatError

POINTS = [[0.0, 1.0, 0.0], [0.0, 1.0, 2.0], [0.0, 1.0, 4.0]]


def test_reads_points_distances_and_detail():
    line = read_ai(ai_bytes(POINTS, left=10.8, right=1.2))
    assert line.positions.tolist() == POINTS
    assert line.distances.tolist() == [0.0, 1.0, 2.0]
    assert line.left.tolist() == pytest.approx([10.8] * 3)
    assert line.right.tolist() == pytest.approx([1.2] * 3)
    assert line.forward.tolist() == [[0.0, 0.0, 1.0]] * 3
    assert line.speed.tolist() == [0.0] * 3


def test_reads_the_target_speed():
    assert read_ai(ai_bytes(POINTS, speed=42.5)).speed.tolist() == [42.5] * 3


def test_ignores_bytes_after_the_detail_block():
    assert len(read_ai(ai_bytes(POINTS) + b"spatial grid").positions) == 3


def test_refuses_other_versions_and_count_mismatch():
    data = ai_bytes(POINTS)
    with pytest.raises(FormatError, match="version 6"):
        read_ai(struct.pack("<i", 6) + data[4:])
    detail_count_at = 16 + 20 * len(POINTS)
    broken = data[:detail_count_at] + struct.pack("<i", 2) + data[detail_count_at + 4 :]
    with pytest.raises(FormatError, match="does not match"):
        read_ai(broken)


def test_every_truncated_prefix_is_refused():
    data = ai_bytes(POINTS)
    for size in range(len(data)):
        with pytest.raises(FormatError):
            read_ai(data[:size])
