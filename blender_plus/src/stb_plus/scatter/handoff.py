"""The placement layer as `.stbg` handoff parts: placements files, grass map PNGs, entries.

Spec: `docs/stbg/handoff/HANDOFF.md` (placements file layout, `instances`) and
`docs/stbg/0.2.0/FORMAT.md` (`vegetation.grass`). The caller (the handoff writer) supplies
which mesh ids draw each kind, since it owns the GLB files; this module owns everything
about where the instances stand.
"""

from __future__ import annotations

import re
import struct
from collections.abc import Mapping, Sequence
from dataclasses import dataclass, field
from typing import Any

import numpy as np

from stb_plus.core import encode_png
from stb_plus.scatter.grass_maps import FULL, GrassMaps
from stb_plus.scatter.layer import TRANSFORM_FLOATS, InstanceSet, PlacementLayer

PLACEMENTS_DIR = "placements"
"""Handoff folder of the placements files."""
MAPS_DIR = "maps"
"""Handoff folder of the grass maps."""
PLACEMENTS_MAGIC = b"STBP"
"""First four bytes of a placements file."""
LAYOUT_VERSION = (0, 1)
"""Layout major and minor version of a placements file."""
HEADER = struct.Struct("<4sHHII")
"""Placements header: magic, major, minor, count, floats per transform."""
GRASS_FILES = {
    "density_map": "grass_density.png",
    "height_map": "grass_height.png",
    "color_map": "grass_color.png",
}
"""Manifest key and file name (in `maps/`) of each grass map."""
UNSAFE_NAME = re.compile(r"[^a-z0-9_.-]+")
"""Characters a handoff file name may not hold."""


@dataclass(frozen=True)
class HandoffParts:
    """What the layer adds to a handoff.

    Attributes:
        files: path (relative to the handoff folder) to bytes.
        instances: `handoff.json` `instances` entries, one per non-empty instance set.
        vegetation: the manifest `vegetation` object, or None when there are no grass maps.

    """

    files: dict[str, bytes] = field(default_factory=dict)
    instances: list[dict[str, Any]] = field(default_factory=list)
    vegetation: dict[str, Any] | None = None


def stbp_bytes(transforms: np.ndarray) -> bytes:
    """The placements file of `transforms`, an (n, 12) array of finite 3x4 matrices.

    Raises ValueError for another shape or a number that is not finite.
    """
    if transforms.ndim != 2 or transforms.shape[1] != TRANSFORM_FLOATS:
        raise ValueError(f"need (n, {TRANSFORM_FLOATS}) transforms, got {transforms.shape}")
    if not np.isfinite(transforms).all():
        raise ValueError("transforms must be finite")
    header = HEADER.pack(PLACEMENTS_MAGIC, *LAYOUT_VERSION, len(transforms), TRANSFORM_FLOATS)
    return header + np.ascontiguousarray(transforms, dtype="<f8").tobytes()


def file_stem(kind: str) -> str:
    """`kind` as a handoff file stem (lower case, `[a-z0-9_.-]` only)."""
    return UNSAFE_NAME.sub("_", kind.lower()).strip("_") or "kind"


def grass_files(maps: GrassMaps) -> dict[str, bytes]:
    """The three grass map PNGs by path: grey density and height, RGB colour."""
    grey = {
        "density_map": np.rint(maps.density * FULL),
        "height_map": np.rint(maps.height * FULL),
    }
    pictures = {key: encode_png(values.astype(np.uint8)) for key, values in grey.items()}
    pictures["color_map"] = encode_png(maps.colour)
    return {f"{MAPS_DIR}/{GRASS_FILES[key]}": png for key, png in pictures.items()}


def instance_entry(
    instances: InstanceSet, mesh_lods: Sequence[str], taken: set[str]
) -> dict[str, Any]:
    """The `handoff.json` entry of `instances`, drawn by `mesh_lods` (mesh ids, best first).

    The id and file stem are the kind's, with a number added if another set has it.
    """
    stem, number = file_stem(instances.kind), 1
    unique = stem
    while unique in taken:
        number += 1
        unique = f"{stem}_{number}"
    taken.add(unique)
    return {
        "id": unique,
        "species": instances.kind,
        "file": f"{PLACEMENTS_DIR}/{unique}.bin",
        "count": instances.count,
        "mesh_lods": list(mesh_lods),
        "impostor": None,
    }


def handoff_parts(layer: PlacementLayer, mesh_lods: Mapping[str, Sequence[str]]) -> HandoffParts:
    """The files and manifest entries `layer` adds to a handoff.

    `mesh_lods` maps each kind to the ids of the meshes that draw it; empty sets are left
    out. Raises KeyError naming a kind that has instances but no meshes.
    """
    parts = HandoffParts()
    taken: set[str] = set()
    for instances in layer.sets:
        if not instances.count:
            continue
        if not mesh_lods.get(instances.kind):
            raise KeyError(f"no meshes given for scatter kind {instances.kind!r}")
        entry = instance_entry(instances, mesh_lods[instances.kind], taken)
        parts.instances.append(entry)
        parts.files[entry["file"]] = stbp_bytes(instances.transforms())
    if layer.grass is not None:
        files = grass_files(layer.grass)
        parts.files.update(files)
        grass = {key: f"{MAPS_DIR}/{name}" for key, name in GRASS_FILES.items()}
        return HandoffParts(parts.files, parts.instances, {"grass": grass})
    return parts
