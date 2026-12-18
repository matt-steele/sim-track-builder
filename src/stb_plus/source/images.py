"""Image inputs: the terrain heightmap (stored) and the aerial photo (referenced only).

The aerial photo is a transient build input: the scene references the file beside the
document and never packs it. A missing or broken input is a problem to report, never an
error (the next-best source takes over in the stage that needs it).
"""

from __future__ import annotations

from collections.abc import Mapping
from pathlib import Path, PurePath
from typing import Any

import numpy as np

from stb_plus.source.records import SourceImage
from stb_plus.terrain import FieldError, heightmap_field


def heightmap(document: Mapping[str, Any], folder: Path) -> tuple[list[SourceImage], list[str]]:
    """The heightmap's values as an image, or a problem when its sidecar is unusable."""
    try:
        field = heightmap_field(document, folder)
    except FieldError as error:
        return [], [f"heightmap not imported: {error}"]
    if field is None:
        return [], []
    values = np.asarray(field.values, dtype=np.float32)
    record = dict(document["terrain"]["heightmap"])
    return [SourceImage("heightmap", "heightmap", values, None, record)], []


def aerial_photo(document: Mapping[str, Any], folder: Path) -> tuple[list[SourceImage], list[str]]:
    """The aerial photo beside the document, by reference, or a problem when it is missing."""
    photo = document.get("aerialPhoto")
    if not photo:
        return [], []
    name = PurePath(str(photo.get("file", "")))
    path = folder / name.name
    if name.name != str(name) or name.name in ("", ".", "..") or not path.is_file():
        return [], [f"aerial photo {name} not found beside the document"]
    return [SourceImage("aerial photo", "aerial photo", None, path, dict(photo))], []
