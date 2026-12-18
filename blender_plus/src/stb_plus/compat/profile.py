"""Loader compatibility profiles: one small JSON file per loader, loaded and checked (FR-14).

A profile says what one loader (vanilla AC1, Formula Libre) reads: kn5 versions,
shaders, UV sets, the largest texture side, vertex colours, LOD distances, more than
one model, and files under `extension/`. Every capability carries `confirmed`: a value nobody has
checked against the real loader yet is a guess, and the package check reports a
mismatch with it as a warning rather than an error. Profile files are untrusted
input: unknown or missing fields and wrong types are refused with a clear error.
"""

from __future__ import annotations

import json
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any, Generic, TypeVar

PROFILES_DIR = Path(__file__).resolve().parents[3] / "profiles"
"""The repository's profile folder (the toolchain runs from a checkout, like the packs)."""
PROFILE_SUFFIX = ".json"
"""Suffix of a profile file; the file name without it is the profile id."""
EXTENSION_MODES = ("read", "ignored", "none")
"""`extensionFiles` values: the loader reads them, never opens them, or they must be absent."""
TOP_KEYS = frozenset({"id", "loader", "capabilities"})
CAPABILITY_KEYS = frozenset({"value", "confirmed", "note"})
"""The exact keys of a profile and of each capability."""

T = TypeVar("T")


class ProfileError(ValueError):
    """Raised for a profile file that is missing, malformed or inconsistent."""


@dataclass(frozen=True)
class Capability(Generic[T]):
    """One thing a loader reads, whether that has been checked, and why it is believed."""

    value: T
    confirmed: bool
    note: str


@dataclass(frozen=True)
class Profile:
    """What one loader reads; see the module docstring for each capability."""

    id: str
    loader: str
    kn5_versions: Capability[frozenset[int]]
    shaders: Capability[frozenset[str]]
    uv_sets: Capability[int]
    max_texture_side: Capability[int]
    vertex_colours: Capability[bool]
    lods: Capability[bool]
    multiple_models: Capability[bool]
    extension_files: Capability[str]


def _ints(raw: object) -> frozenset[int]:
    """A non-empty list of whole numbers (bools refused, as JSON true is not 1 here)."""
    if not isinstance(raw, list) or not raw:
        raise TypeError("a non-empty list of whole numbers")
    if not all(isinstance(v, int) and not isinstance(v, bool) for v in raw):
        raise TypeError("a non-empty list of whole numbers")
    return frozenset(raw)


def _names(raw: object) -> frozenset[str]:
    """A non-empty list of non-empty names without repeats."""
    if not isinstance(raw, list) or not raw or not all(isinstance(v, str) and v for v in raw):
        raise TypeError("a non-empty list of names")
    if len(set(raw)) != len(raw):
        raise TypeError("a list of names without repeats")
    return frozenset(raw)


def _count(raw: object) -> int:
    """A whole number of at least 1."""
    if not isinstance(raw, int) or isinstance(raw, bool) or raw < 1:
        raise TypeError("a whole number of at least 1")
    return raw


def _flag(raw: object) -> bool:
    """Accepts only JSON true or false."""
    if not isinstance(raw, bool):
        raise TypeError("true or false")
    return raw


def _mode(raw: object) -> str:
    """One of EXTENSION_MODES."""
    if raw not in EXTENSION_MODES:
        raise TypeError(f"one of {', '.join(EXTENSION_MODES)}")
    return str(raw)


CAPABILITIES: dict[str, tuple[str, Callable[[object], Any]]] = {
    "kn5Versions": ("kn5_versions", _ints),
    "shaders": ("shaders", _names),
    "uvSets": ("uv_sets", _count),
    "maxTextureSide": ("max_texture_side", _count),
    "vertexColours": ("vertex_colours", _flag),
    "lods": ("lods", _flag),
    "multipleModels": ("multiple_models", _flag),
    "extensionFiles": ("extension_files", _mode),
}
"""Each capability's JSON name, its `Profile` field and the parser for its value."""


def parse_profile(raw: object, expected_id: str) -> Profile:
    """A profile from parsed JSON whose `id` must equal `expected_id` (the file name).

    Raises ProfileError naming the first field that is missing, unknown or of the wrong type.
    """
    # Step 1: the top level, exactly the known keys.
    top = _exact_keys(raw, TOP_KEYS, "profile")
    if top["id"] != expected_id:
        raise ProfileError(f"profile id {top['id']!r} does not match its file {expected_id!r}")
    if not isinstance(top["loader"], str) or not top["loader"]:
        raise ProfileError(f"{expected_id}: loader must be a non-empty name")
    # Step 2: every capability, exactly once, each value through its own parser.
    given = _exact_keys(
        top["capabilities"], frozenset(CAPABILITIES), f"{expected_id}: capabilities"
    )
    fields = {
        field: _capability(given[name], f"{expected_id}: {name}", parse)
        for name, (field, parse) in CAPABILITIES.items()
    }
    return Profile(id=expected_id, loader=top["loader"], **fields)


def _capability(raw: object, where: str, parse: Callable[[object], Any]) -> Capability[Any]:
    """One capability: its value through `parse`, a `confirmed` flag and a non-empty note."""
    entry = _exact_keys(raw, CAPABILITY_KEYS, where)
    if not isinstance(entry["confirmed"], bool):
        raise ProfileError(f"{where}: confirmed must be true or false")
    if not isinstance(entry["note"], str) or not entry["note"]:
        raise ProfileError(f"{where}: note must say why the value is believed")
    try:
        value = parse(entry["value"])
    except TypeError as error:
        raise ProfileError(f"{where}: value must be {error}") from error
    return Capability(value, entry["confirmed"], entry["note"])


def _exact_keys(raw: object, keys: frozenset[str], where: str) -> dict[str, Any]:
    """`raw` as an object with exactly `keys`; ProfileError naming a missing or unknown one."""
    if not isinstance(raw, dict):
        raise ProfileError(f"{where} must be a JSON object")
    missing, unknown = sorted(keys - raw.keys()), sorted(raw.keys() - keys)
    if missing:
        raise ProfileError(f"{where}: missing {', '.join(missing)}")
    if unknown:
        raise ProfileError(f"{where}: unknown {', '.join(unknown)}")
    return raw


def load_profile(path: Path) -> Profile:
    """Reads and checks one profile file; its file name (without `.json`) is its id.

    Raises ProfileError for bad JSON or content, OSError when the file cannot be read.
    """
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise ProfileError(f"{path.name}: {error}") from error
    return parse_profile(raw, path.name.removesuffix(PROFILE_SUFFIX))


def load_profiles(folder: Path = PROFILES_DIR) -> tuple[Profile, ...]:
    """Every profile in `folder`, sorted by id; ProfileError when there are none."""
    paths = sorted(folder.glob(f"*{PROFILE_SUFFIX}"))
    if not paths:
        raise ProfileError(f"no profiles in {folder.name}/")
    return tuple(load_profile(path) for path in paths)
