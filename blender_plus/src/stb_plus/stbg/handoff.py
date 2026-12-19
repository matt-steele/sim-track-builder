"""The `.stbg` handoff folder for a track: meshes, materials and the manifest parts.

`build_handoff` takes what the kn5 export is written from (the finished models, in the
Blender build the scene's Game collection), the package's surfaces and the editor's
document, and returns every file of the folder (spec: `docs/stbg/handoff/HANDOFF.md`).
Terrain, the road surface grid, vegetation and instance sets are other tickets
(STBG-10, STBG-6) and are left out; `stbg-check` and `stbg-pack` accept the result.
"""

from __future__ import annotations

import json
import shutil
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus import __version__
from stb_plus.build import LineFrames
from stb_plus.core import Kn5, PlacedModel, Section, TrackPackage
from stb_plus.core.naming import ROLE_MARKER
from stb_plus.scatter import ScatterBuild
from stb_plus.stbg import lap
from stb_plus.stbg.constants import (
    CHUNK_SIZE_M,
    EXTENT_LIMIT_M,
    FRICTION_FLOOR,
    GENERATOR_NAME,
    GENERIC_CLASS,
    HANDOFF_FILE,
    HANDOFF_FORMAT,
    HANDOFF_VERSION,
    MAX_LOCAL_HEIGHT_M,
    SURFACE_CLASSES,
)
from stb_plus.stbg.materials import MaterialTable
from stb_plus.stbg.meshes import Placement, mesh_files, mesh_nodes, mesh_tags
from stb_plus.stbg.scatter import ScatterParts, scatter_groups, scatter_parts
from stb_plus.stbg.textures import TextureFiles

VALID_TRACK_KEY = "IS_VALID_TRACK"
"""surfaces.ini key that says a surface counts for track limits."""


@dataclass(frozen=True)
class Handoff:
    """A handoff folder in memory: its document and every other file by relative path."""

    document: dict[str, Any]
    files: dict[str, bytes]

    def write(self, folder: Path, *, replace: bool = False) -> None:
        """Writes the folder.

        With `replace`, an earlier handoff folder (one with a `handoff.json`) is removed
        first; anything else already at `folder` is never touched. Raises FileExistsError
        when `folder` exists and is not such an earlier handoff (or `replace` is off).
        """
        if replace and (folder / HANDOFF_FILE).is_file() and not folder.is_symlink():
            shutil.rmtree(folder)
        folder.mkdir(parents=True)
        (folder / HANDOFF_FILE).write_text(json.dumps(self.document, indent=2), encoding="utf-8")
        for relative, data in self.files.items():
            target = folder / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)


def surfaces(sections: tuple[Section, ...]) -> list[dict[str, Any]]:
    """The manifest surfaces for the package's `[SURFACE_n]` sections."""
    out = []
    for section in sections:
        key = section.values.get("KEY", "")
        if not key:
            continue
        out.append(
            {
                "id": key.lower(),
                "class": SURFACE_CLASSES.get(key, GENERIC_CLASS),
                "friction": max(section.number("FRICTION"), FRICTION_FLOOR),
                "rolling_resistance": 0.0,
                "is_valid_track": section.values.get(VALID_TRACK_KEY, "0") == "1",
            }
        )
    return out


def _track(document: dict[str, Any], package: TrackPackage) -> dict[str, Any]:
    """The manifest `track` block."""
    meta = document["meta"]
    return {
        "id": package.track_id,
        "name": str(meta.get("displayName", package.track_id)),
        "closed": bool(meta["closed"]),
        "length_m": float(meta["lapLengthM"]),
    }


def _world() -> dict[str, Any]:
    """The manifest `world` block."""
    return {
        "units": "metres",
        "up_axis": "+y",
        "extent_limit_m": EXTENT_LIMIT_M,
        "chunk_size_m": CHUNK_SIZE_M,
        "max_local_height_m": MAX_LOCAL_HEIGHT_M,
    }


def _lap(document: dict[str, Any], line: LineFrames) -> dict[str, Any]:
    """The manifest's lap parts: racing line, timing, spawns, cameras and lighting."""
    return {
        "racing_line": lap.racing_line(line),
        "timing": lap.timing(document, line),
        "spawns": lap.spawns(document),
        "cameras": [],
        "lighting": lap.lighting(document),
    }


class _Parts:
    """What the models contribute: meshes, their GLB files, materials and textures."""

    def __init__(self) -> None:
        """Nothing collected yet."""
        self.textures = TextureFiles()
        self.materials = MaterialTable(self.textures)
        self.meshes: list[dict[str, Any]] = []
        self.blobs: dict[str, bytes] = {}
        self.taken: set[str] = set()

    def add_model(
        self, model: PlacedModel, kn5: Kn5, keys: tuple[str, ...], skip: frozenset[str]
    ) -> None:
        """Adds every mesh of one placed kn5.

        Nodes named in `skip` (with what hangs under them) are not exported.
        Raises ValueError when the model is placed with a rotation, a mesh sits under a
        moved node or a material names a texture the kn5 lacks.
        """
        if any(model.rotation):
            raise ValueError(f"model {model.file!r} is placed with a rotation")
        textures = {texture.name: texture for texture in kn5.textures}
        offset = np.asarray(model.position, dtype=np.float64)
        ids: dict[int, str] = {}
        for node, unmoved in mesh_nodes(kn5, skip):
            mesh = node.mesh
            tags = mesh_tags(node, keys)
            # why: a marker's box is only a gizmo; its place comes from the document's spawns.
            if mesh is None or tags.role == ROLE_MARKER:
                continue
            if not unmoved:
                raise ValueError(f"mesh {node.name!r} sits under a moved node")
            source = kn5.materials[mesh.material_id]
            if mesh.material_id not in ids:
                ids[mesh.material_id] = self.materials.resolve(source, textures)
            placement = Placement(offset, (source.name, ids[mesh.material_id]), self.taken)
            for built in mesh_files(node, tags, placement):
                self.meshes.append(built.entry)
                self.blobs[built.path] = built.data


@dataclass(frozen=True)
class Extras:
    """What the build adds to the document's own data: the road's frames and the scatter."""

    frames: LineFrames | None = None
    """The racing line laid on the finished road (None: level frames from the document)."""
    scatter: ScatterBuild | None = None
    """The placed scatter, whose instance sets and grass maps the handoff carries."""


def build_handoff(
    package: TrackPackage,
    models: list[tuple[str, Kn5]],
    document: dict[str, Any],
    extras: Extras | None = None,
) -> Handoff:
    """The handoff folder for `models` (the kn5 files the package is written from).

    `models` are (models.ini file, Kn5) pairs; the package supplies each file's placement
    and the surfaces. `frames` is the racing line laid on the finished road (None: level
    frames from the document). Raises ValueError for what `_Parts.add_model` refuses, a
    file the package does not list, or a document with no racing line to take frames from.
    """
    # Step 1: the models' meshes and materials.
    keys = tuple(section.values.get("KEY", "") for section in package.surfaces)
    placed = {model.file: model for model in package.models}
    parts = _Parts()
    extras = extras or Extras()
    skipped = scatter_groups(extras.scatter)
    for file, kn5 in models:
        if file not in placed:
            raise ValueError(f"model {file!r} is not in the package")
        parts.add_model(placed[file], kn5, keys, skipped)
    # Step 2: the manifest parts, the document's lap data after them.
    line = extras.frames if extras.frames is not None else lap.level_frames(document)
    scattered = (
        scatter_parts(extras.scatter, parts.materials, parts.taken)
        if extras.scatter is not None
        else ScatterParts()
    )
    handoff = {
        "handoff_format": HANDOFF_FORMAT,
        "handoff_version": HANDOFF_VERSION,
        "generator": {"name": GENERATOR_NAME, "version": __version__},
        "track": _track(document, package),
        "world": _world(),
        "surfaces": surfaces(package.surfaces),
        "materials": list(parts.materials.items.values()),
        "lod_groups": [],
        "meshes": [*parts.meshes, *scattered.meshes],
        "instances": scattered.instances,
        **_lap(document, line),
    }
    if scattered.vegetation is not None:
        handoff["vegetation"] = scattered.vegetation
    files = {**parts.textures.files, **parts.blobs, **scattered.files}
    return Handoff(handoff, files)
