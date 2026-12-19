"""Package-safe names: ids, file stems and unique choices among taken ones."""

from __future__ import annotations

import re
from collections.abc import Container
from pathlib import PurePosixPath

from stb_plus.stbg.constants import NAME_PATTERN

FALLBACK_NAME = "unnamed"
"""Name used when nothing of the original survives."""


def safe_name(name: str) -> str:
    """`name` lowercased with its extension dropped and unsafe characters made `_`."""
    stem = PurePosixPath(name.replace("\\", "/")).stem or name
    cleaned = re.sub(NAME_PATTERN, "_", stem.lower()).strip("_.")
    return cleaned or FALLBACK_NAME


def unique(name: str, taken: Container[str]) -> str:
    """`name`, or `name_2`, `name_3`... the first one not in `taken`."""
    if name not in taken:
        return name
    number = 2
    while f"{name}_{number}" in taken:
        number += 1
    return f"{name}_{number}"
