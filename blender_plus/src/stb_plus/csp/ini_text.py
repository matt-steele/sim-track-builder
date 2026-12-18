"""Deterministic INI text for CSP config files.

The same sections always give the same bytes: sections and keys keep the order they
are given in, values are written as given, and lines end in CRLF like the editor's
AC1 ini files. The output reads back with `stb_plus.core.parse_ini`.
"""

from __future__ import annotations

import re
from collections.abc import Sequence
from dataclasses import dataclass

LINE_END = "\r\n"
"""Line ending of AC1 ini files (the editor's `data/*.ini` use CRLF)."""
COMMENT = ";"
"""Comment marker CSP and AC1 both read."""
SAFE_NAME = re.compile(r"^[A-Za-z0-9_.]+$")
"""Section names and keys: letters, digits, underscore and dot only."""
UNSAFE_VALUE = re.compile(r"[\r\n;\[\]]|//")
"""Characters that would end a value early or start a new line or section."""


@dataclass(frozen=True)
class IniSection:
    """One `[NAME]` section with its keys in the order they are written."""

    name: str
    values: tuple[tuple[str, str], ...]


def format_ini(sections: Sequence[IniSection], header: Sequence[str] = ()) -> str:
    """The INI text for `sections`, after `header` written as comment lines.

    Raises ValueError for a section name or key outside `SAFE_NAME`, a value holding
    a line break, a comment marker or a bracket, or a header line holding a line
    break, so the text always reads back as the same sections.
    """
    # Step 1: the header comments, then a blank line before the first section.
    lines = []
    for text in header:
        _require(not any(c in text for c in "\r\n"), f"header line {text!r} spans lines")
        lines.append(f"{COMMENT} {text}".rstrip())
    if lines:
        lines.append("")
    # Step 2: each section, its keys, and a blank line after it.
    for section in sections:
        _require(SAFE_NAME.match(section.name) is not None, f"bad section {section.name!r}")
        lines.append(f"[{section.name}]")
        for key, value in section.values:
            _require(SAFE_NAME.match(key) is not None, f"bad key {key!r}")
            _require(UNSAFE_VALUE.search(value) is None, f"bad value {value!r} for {key}")
            lines.append(f"{key}={value}")
        lines.append("")
    return LINE_END.join(lines)


def _require(condition: bool, message: str) -> None:
    """Raises ValueError with `message` unless `condition` holds."""
    if not condition:
        raise ValueError(message)
