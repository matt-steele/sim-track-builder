"""Little-endian binary reading shared by the AC1 file readers (`.kn5`, `.ai`).

The AC1 formats are little-endian throughout, and strings are an int32 byte length
followed by the bytes with no terminator (see the format notes upstream,
`claude_log/archive/AC1_FORMAT_NOTES.md` in sim-track-builder).
"""

from __future__ import annotations

import struct
from typing import Any

import numpy as np

STRING_ENCODING = "utf-8"
"""Encoding of AC1 strings. Names are ASCII in practice; UTF-8 reads them unchanged."""


class FormatError(ValueError):
    """Raised when bytes do not follow the expected AC1 layout."""


class Reader:
    """A cursor over a byte buffer that reads AC1 primitives and checks bounds."""

    def __init__(self, data: bytes) -> None:
        """Starts reading `data` at offset 0."""
        self.data = data
        self.offset = 0

    def take(self, size: int) -> bytes:
        """Returns the next `size` bytes and moves past them.

        Raises FormatError if fewer than `size` bytes are left or `size` is negative.
        """
        # Refuse a negative size or a read past the end, which a damaged file produces.
        end = self.offset + size
        if size < 0 or end > len(self.data):
            raise FormatError(
                f"need {size} bytes at offset {self.offset}, file has {len(self.data)}"
            )
        chunk = self.data[self.offset : end]
        self.offset = end
        return chunk

    def unpack(self, fmt: str) -> tuple[Any, ...]:
        """Reads one `struct` record in little-endian order (`fmt` without the `<`)."""
        layout = struct.Struct("<" + fmt)
        return layout.unpack(self.take(layout.size))

    def i32(self) -> int:
        """Reads a signed 32-bit integer."""
        return int(self.unpack("i")[0])

    def u8(self) -> int:
        """Reads one unsigned byte."""
        return int(self.unpack("B")[0])

    def f32(self) -> float:
        """Reads a 32-bit float."""
        return float(self.unpack("f")[0])

    def count(self, limit: int) -> int:
        """Reads an int32 count and checks it lies in 0..`limit`."""
        # A count outside the range means the cursor is misaligned or the file is damaged.
        value = self.i32()
        if not 0 <= value <= limit:
            raise FormatError(f"count {value} out of range 0..{limit} at offset {self.offset - 4}")
        return value

    def string(self) -> str:
        """Reads an int32-length string."""
        size = self.count(len(self.data) - self.offset)
        return self.take(size).decode(STRING_ENCODING)

    def array(self, dtype: str, shape: tuple[int, ...]) -> np.ndarray:
        """Reads a little-endian array of `dtype` (such as `"f4"`) with the given shape."""
        # Read the bytes, then view them as a copy so the result owns its memory.
        item = np.dtype("<" + dtype)
        total = int(np.prod(shape)) if shape else 1
        raw = self.take(item.itemsize * total)
        return np.frombuffer(raw, dtype=item).reshape(shape).copy()

    def remaining(self) -> int:
        """Bytes left after the cursor."""
        return len(self.data) - self.offset


INT32_MAX = (1 << 31) - 1
"""Largest value an AC1 int32 count or length may hold."""


class Writer:
    """Collects AC1 primitives in little-endian order; the mirror of `Reader`."""

    def __init__(self) -> None:
        """Starts an empty buffer."""
        self.parts: list[bytes] = []

    def raw(self, data: bytes) -> None:
        """Appends `data` unchanged."""
        self.parts.append(bytes(data))

    def pack(self, fmt: str, *values: Any) -> None:
        """Appends one `struct` record in little-endian order (`fmt` without the `<`)."""
        self.parts.append(struct.pack("<" + fmt, *values))

    def i32(self, value: int) -> None:
        """Appends a signed 32-bit integer; raises FormatError when it does not fit."""
        # why: struct would raise its own error; FormatError keeps one error type for callers.
        if not -INT32_MAX - 1 <= value <= INT32_MAX:
            raise FormatError(f"{value} does not fit in an int32")
        self.pack("i", value)

    def u8(self, value: int) -> None:
        """Appends one unsigned byte."""
        if not 0 <= value <= 0xFF:
            raise FormatError(f"{value} does not fit in a byte")
        self.pack("B", value)

    def f32(self, value: float) -> None:
        """Appends a 32-bit float."""
        self.pack("f", value)

    def string(self, text: str) -> None:
        """Appends an int32-length string."""
        data = text.encode(STRING_ENCODING)
        self.i32(len(data))
        self.raw(data)

    def array(self, values: np.ndarray, dtype: str) -> None:
        """Appends an array as little-endian `dtype` (such as `"f4"`), row by row."""
        self.raw(np.ascontiguousarray(values, dtype=np.dtype("<" + dtype)).tobytes())

    def getvalue(self) -> bytes:
        """Everything appended so far, as one bytes object."""
        return b"".join(self.parts)
