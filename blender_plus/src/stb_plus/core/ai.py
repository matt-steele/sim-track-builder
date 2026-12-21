"""Reader for AC1 AI line files (`ai/fast_lane.ai`, `ai/pit_lane.ai`), version 7.

Layout (sim-track-builder `claude_log/archive/AC1_FORMAT_NOTES.md`): a 4 x int32 header
(version, point count, lap time, sample count); 20 bytes per point (x, y, z,
distance, index); an int32 count; then 18 floats of detail per point. Detail slots
5 and 6 are the distances from the line to the left and right road edges, and 13
to 15 the forward vector. A fast lane may have more bytes after the detail block
(a spatial grid AC does not need); they are ignored. Slot 0 is the target speed.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.core.binary import FormatError, Reader

SUPPORTED_VERSION = 7
"""The AI file version AC1 and sim-track-builder use."""
POINT_FLOATS = 5
"""Values per point record: x, y, z, distance, index (index read as float bits)."""
DETAIL_FLOATS = 18
"""Floats per detail record."""
DETAIL_SPEED = 0
"""Detail slot holding the line's target speed, m/s (18 to 66 on Cholla r2)."""
DETAIL_LEFT, DETAIL_RIGHT = 5, 6
"""Detail slots holding the distance to the left and right road edges, metres."""
DETAIL_FORWARD = slice(13, 16)
"""Detail slots holding the unit forward vector."""
MAX_POINTS = 1 << 20
"""Upper bound on the point count, to fail fast on a damaged file."""


@dataclass(frozen=True)
class AiLine:
    """An AI line: positions, distances and the per-point detail records."""

    positions: np.ndarray = field(repr=False)
    distances: np.ndarray = field(repr=False)
    detail: np.ndarray = field(repr=False)

    @property
    def speed(self) -> np.ndarray:
        """Target speed at each point, m/s (0 where the file gives none)."""
        return self.detail[:, DETAIL_SPEED]

    @property
    def left(self) -> np.ndarray:
        """Distance from each point to the left road edge, metres."""
        return self.detail[:, DETAIL_LEFT]

    @property
    def right(self) -> np.ndarray:
        """Distance from each point to the right road edge, metres."""
        return self.detail[:, DETAIL_RIGHT]

    @property
    def forward(self) -> np.ndarray:
        """Unit forward vector at each point, shape (n, 3)."""
        return self.detail[:, DETAIL_FORWARD]


def read_ai(data: bytes) -> AiLine:
    """Parses an AI line file from its bytes.

    Raises FormatError on a wrong version, a damaged record or mismatched counts.
    """
    # Step 1: header.
    reader = Reader(data)
    version = reader.i32()
    if version != SUPPORTED_VERSION:
        raise FormatError(f"AI file version {version} is not supported")
    count = reader.count(MAX_POINTS)
    reader.take(8)
    # Step 2: points; the index column is an int32, so read the rows as raw words.
    rows = reader.array("f4", (count, POINT_FLOATS)).astype(np.float64)
    # Step 3: the detail block must describe the same points.
    if reader.count(MAX_POINTS) != count:
        raise FormatError("AI detail count does not match the point count")
    detail = reader.array("f4", (count, DETAIL_FLOATS)).astype(np.float64)
    return AiLine(rows[:, 0:3], rows[:, 3], detail)
