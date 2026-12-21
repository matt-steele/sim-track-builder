"""The `.stbg` handoff folder for a track: meshes, materials and the manifest parts.

`build_handoff` takes what the kn5 export is written from (the finished models, in the
Blender build the scene's Game collection), the package's surfaces and the editor's
document, and returns every file of the folder (spec: `docs/stbg/handoff/HANDOFF.md`).
The terrain and the road surface grid are sampled from the collision meshes (STBG-10);
`stbg-check` and `stbg-pack` accept the result.
"""

from __future__ import annotations

import json
import shutil
from collections.abc import Mapping
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

import numpy as np

from stb_plus import __version__
from stb_plus.build import LineFrames
from stb_plus.core import ROLE_PHYSICS, Kn5, PlacedModel, Section, TrackPackage
from stb_plus.core.naming import ROLE_MARKER
from stb_plus.presets import Preset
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
from stb_plus.stbg.fit import budget_entry, fit_scatter
from stb_plus.stbg.ground import Geometry
from stb_plus.stbg.ground_look import parse_look
from stb_plus.stbg.materials import MaterialTable
from stb_plus.stbg.meshes import Placement, mesh_files, mesh_nodes, mesh_role, mesh_tags
from stb_plus.stbg.road_grid import road_parts
from stb_plus.stbg.scatter import ScatterParts, scatter_groups, scatter_parts
from stb_plus.stbg.terrain import terrain_parts
from stb_plus.stbg.textures import TextureFiles

VALID_TRACK_KEY = "IS_VALID_TRACK"
"""surfaces.ini key that says a surface counts for track limits."""


@dataclass(frozen=True)
class Handoff:
    """A handoff folder in memory: its document and every other file by relative path."""

    document: dict[str, Any]
    files: dict[str, bytes]
    report: dict[str, Any] = field(default_factory=dict)
    """The handoff's cost against the preset's track budget and the cuts made (`stbg.fit`)."""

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
        self.geometry = Geometry()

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
            self._collect(mesh, tags, offset)

    def _collect(self, mesh: Any, tags: Any, offset: np.ndarray) -> None:
        """Keeps a collision mesh's world triangles for the terrain and road grids."""
        if tags.role != ROLE_PHYSICS or tags.surface is None:
            return
        vertices = np.asarray(mesh.vertices, dtype=np.float32).reshape(-1, 11)[:, 0:3]
        triangles = (vertices.astype(np.float64) + offset)[np.asarray(mesh.indices)]
        self.geometry.add(tags.surface.lower(), mesh_role(tags), triangles.reshape(-1, 3, 3))


@dataclass(frozen=True)
class Extras:
    """What the build adds to the document's own data: the road's frames and the scatter."""

    frames: LineFrames | None = None
    """The racing line laid on the finished road (None: level frames from the document)."""
    scatter: ScatterBuild | None = None
    """The placed scatter, whose instance sets and grass maps the handoff carries."""
    preset: Preset | None = None
    """The preset whose track budget the handoff is held to (None: no budget check)."""


@dataclass(frozen=True)
class _Ground:
    """What the ground and the scatter on it add: manifest blocks, files and instance sets."""

    scattered: ScatterParts
    entries: dict[str, Any]
    files: dict[str, bytes]


def _ground(
    parts: _Parts,
    table: list[dict[str, Any]],
    extras: Extras,
    document: dict[str, Any],
) -> _Ground:
    """The terrain, the scatter drawn on its grid, and the road grid (STBG-10)."""
    ids = [surface["id"] for surface in table]
    lawn = extras.scatter.pack.biome_look.lawn if extras.scatter is not None else None
    terrain = terrain_parts(parts.geometry, ids, parse_look(document, lawn))
    grid = terrain.grid if terrain is not None else None
    scattered = ScatterParts()
    if extras.scatter is not None:
        scattered = scatter_parts(extras.scatter, parts.materials, parts.taken, grid)
    line = extras.frames if extras.frames is not None else lap.level_frames(document)
    road = road_parts(parts.geometry, ids, line, float(document["meta"]["lapLengthM"]))
    entries: dict[str, Any] = {}
    files: dict[str, bytes] = {}
    for key, made in (("terrain", terrain), ("road_surface", road)):
        if made is not None:
            entries[key] = made.entry
            files.update(made.files)
    return _Ground(scattered, entries, files)


def _model_parts(
    package: TrackPackage, models: list[tuple[str, Kn5]], skipped: frozenset[str]
) -> _Parts:
    """The meshes and materials of `models`; raises ValueError for a file the package lacks."""
    keys = tuple(section.values.get("KEY", "") for section in package.surfaces)
    placed = {model.file: model for model in package.models}
    parts = _Parts()
    for file, kn5 in models:
        if file not in placed:
            raise ValueError(f"model {file!r} is not in the package")
        parts.add_model(placed[file], kn5, keys, skipped)
    return parts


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
    extras = extras or Extras()
    parts = _model_parts(package, models, scatter_groups(extras.scatter))
    # why: the instances must follow the kn5's auto-reduce cuts, and fit the budget themselves.
    reduced: tuple[Any, ...] = ()
    if extras.preset is not None:
        fitted, reduced = fit_scatter(extras.scatter, models, extras.preset)
        extras = replace(extras, scatter=fitted)
    # Step 2: the manifest parts, the document's lap data after them.
    line = extras.frames if extras.frames is not None else lap.level_frames(document)
    table = surfaces(package.surfaces)
    ground = _ground(parts, table, extras, document)
    scattered = ground.scattered
    handoff = {
        "handoff_format": HANDOFF_FORMAT,
        "handoff_version": HANDOFF_VERSION,
        "generator": {"name": GENERATOR_NAME, "version": __version__},
        "track": _track(document, package),
        "world": _world(),
        "surfaces": table,
        "materials": list(parts.materials.items.values()),
        "lod_groups": [],
        "meshes": [*parts.meshes, *scattered.meshes],
        "instances": scattered.instances,
        **_lap(document, line),
    }
    if scattered.vegetation is not None:
        handoff["vegetation"] = scattered.vegetation
    _apply_biome_look(handoff["lighting"], scattered.biome, document)
    files = {**parts.textures.files, **parts.blobs, **scattered.files, **ground.files}
    document_out = {**handoff, **ground.entries}
    report = budget_entry(document_out, files, (models, extras.scatter, extras.preset), reduced)
    return Handoff(document_out, files, report)


def _apply_biome_look(lighting: dict[str, Any], biome: Any, document: Mapping[str, Any]) -> None:
    """Put the pack's ground, `post` and `fog` defaults under the track's own look keys.

    `exposure_ev` is a top-level lighting field, so the pack's value applies when the track's
    `look.post` does not set one. Edits `lighting` in place; does nothing for a pack without them.
    """
    ground = biome.ground_entry(lighting.get("ground"))
    if ground:
        lighting["ground"] = ground
    look = document.get("look", {})
    own_post = dict(lighting.get("post", {}))
    post = biome.post_entry(own_post)
    if "exposure_ev" in post:
        exposure = post.pop("exposure_ev")
        if "exposure_ev" not in look.get("post", {}):
            lighting["exposure_ev"] = exposure
    if post:
        lighting["post"] = post
    # why: the pack's fog beats the haze-derived default but not the track's own `look.fog`.
    lighting["fog"] = {**lighting["fog"], **biome.fog_entry(), **look.get("fog", {})}
    # why: the pack styles the track's own water, and gives every tree the biome's leaf look.
    water = biome.water_entry(lighting.get("water"))
    if water:
        lighting["water"] = water
    foliage = biome.foliage_entry(look.get("foliage"))
    if foliage:
        lighting["foliage"] = foliage
