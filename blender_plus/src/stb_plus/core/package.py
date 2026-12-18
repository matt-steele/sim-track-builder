"""Loading an AC1 track package (the editor's export) into memory.

Reads only the files the contract names: `models.ini`, each listed `.kn5`,
`data/surfaces.ini` and `ui/ui_track.json`, plus a hash of every file so pipeline
stages can cache by input. It never writes to the package.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from typing import Any

from stb_plus.core.ini import Section, parse_ini
from stb_plus.core.kn5 import Kn5, read_kn5
from stb_plus.core.source import PackageSource

MODELS_INI = "models.ini"
SURFACES_INI = "data/surfaces.ini"
UI_TRACK = "ui/ui_track.json"
"""Paths inside a track package, relative, forward slashes."""
TEXT_ENCODING = "utf-8-sig"
"""Encoding of the text files; `-sig` drops a byte-order mark if one is there."""
VEC3_LENGTH = 3
"""Values in a models.ini POSITION or ROTATION."""

Vec3 = tuple[float, float, float]


class PackageError(ValueError):
    """Raised when a package lacks something the contract needs, or it is malformed."""


@dataclass(frozen=True)
class PlacedModel:
    """One `[MODEL_n]` entry: a kn5 and where it sits."""

    file: str
    position: Vec3
    rotation: Vec3
    kn5: Kn5


@dataclass(frozen=True)
class FileEntry:
    """One file of the package with its size and SHA-256."""

    path: str
    size: int
    sha256: str


@dataclass(frozen=True)
class TrackPackage:
    """An AC1 track package read into memory."""

    track_id: str
    models: tuple[PlacedModel, ...]
    surfaces: tuple[Section, ...]
    ui: dict[str, Any]
    files: tuple[FileEntry, ...]


def load_package(source: PackageSource) -> TrackPackage:
    """Reads the package from `source`; the source's name is the track id.

    Raises PackageError for a malformed text file or no models, SourceError for a
    missing file, and the binary readers' FormatError for a damaged kn5.
    """
    # Step 1: which models make up the track.
    sections = parse_ini(_text(source, MODELS_INI))
    models = tuple(_model(source, s) for s in sections)
    if not models:
        raise PackageError(f"{MODELS_INI} lists no models")
    # Step 2: surfaces and the UI details.
    surfaces = tuple(parse_ini(_text(source, SURFACES_INI)))
    try:
        ui = json.loads(_text(source, UI_TRACK))
    except json.JSONDecodeError as error:
        raise PackageError(f"{UI_TRACK}: {error}") from error
    if not isinstance(ui, dict):
        raise PackageError(f"{UI_TRACK} is not a JSON object")
    return TrackPackage(source.name, models, surfaces, ui, file_entries(source))


def file_entries(source: PackageSource) -> tuple[FileEntry, ...]:
    """Every file of the package, sorted by path, with its size and SHA-256."""
    entries = []
    for path in source.paths():
        data = source.read(path)
        entries.append(FileEntry(path, len(data), hashlib.sha256(data).hexdigest()))
    return tuple(entries)


def _model(source: PackageSource, section: Section) -> PlacedModel:
    """Reads one `[MODEL_n]` section and its kn5."""
    name = section.values.get("FILE")
    if not name:
        raise PackageError(f"{MODELS_INI} [{section.name}] has no FILE")
    position = _vec3(section, "POSITION")
    rotation = _vec3(section, "ROTATION")
    return PlacedModel(name, position, rotation, read_kn5(source.read(name)))


def _vec3(section: Section, key: str) -> Vec3:
    """A comma-separated x,y,z value; a missing key means the origin."""
    raw = section.values.get(key, "0,0,0")
    try:
        parts = [float(v) for v in raw.split(",")]
    except ValueError as error:
        raise PackageError(f"{MODELS_INI} [{section.name}] {key}={raw!r}") from error
    if len(parts) != VEC3_LENGTH:
        raise PackageError(f"{MODELS_INI} [{section.name}] {key}={raw!r} is not x,y,z")
    return (parts[0], parts[1], parts[2])


def _text(source: PackageSource, relative: str) -> str:
    """The text of a required file."""
    try:
        return source.read(relative).decode(TEXT_ENCODING)
    except UnicodeDecodeError as error:
        raise PackageError(f"{relative} is not UTF-8 text") from error
