"""The biome's runtime look: grass and ground-shader defaults a scatter pack gives every track.

The look lives in the pack's `pack.json` under `scatter.biomeLook`, with two optional parts in
the `.stbg` manifest's own key names: `grass` (the grass field's `vegetation.grass.look`, such as
straw blade colour and tuft size) and `ground` (the ground shader's `lighting.ground`, such as
gravel grain, rock strata relief and far scrub speckle). Every track built with the pack draws
with them, so a biome looks the same on every track; a track's own `look.ground` keys win over the
pack's. The `.stbg` schemas check the key names when the handoff is written.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from types import MappingProxyType
from typing import Any

from stb_plus.scatter.rules import SECTION, RuleError

KEY = "biomeLook"
"""Key of the biome look inside the pack's scatter section."""
PARTS = ("grass", "ground")
"""The parts a biome look may have."""
COLOUR_LENGTH = 3
"""A colour value is this many numbers (linear RGB)."""

Value = float | tuple[float, ...]
"""A look value: a number or a linear RGB colour."""


def _frozen(values: Mapping[str, Value] | None = None) -> Mapping[str, Value]:
    """A read-only copy of `values` (empty when None)."""
    return MappingProxyType(dict(values or {}))


@dataclass(frozen=True)
class BiomeLook:
    """A pack's runtime look defaults.

    Attributes:
        grass: the grass field's look keys and values; empty when the pack sets none.
        ground: the ground shader's keys and values; empty when the pack sets none.

    """

    grass: Mapping[str, Value] = field(default_factory=_frozen)
    ground: Mapping[str, Value] = field(default_factory=_frozen)

    def grass_entry(self) -> dict[str, Any]:
        """The grass look as manifest JSON (colours as lists)."""
        return _as_json(self.grass)

    def ground_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The ground block as manifest JSON: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.ground), **dict(own or {})}


def biome_look_from(manifest: Mapping[str, Any]) -> BiomeLook:
    """The biome look in a pack `manifest`; empty when it has none. Raises RuleError if bad."""
    section = manifest.get(SECTION)
    entry = section.get(KEY) if isinstance(section, Mapping) else None
    if entry is None:
        return BiomeLook()
    if not isinstance(entry, Mapping):
        raise RuleError(f"{KEY} must be an object, got {entry!r}")
    unknown = sorted(set(entry) - set(PARTS))
    if unknown:
        raise RuleError(f"{KEY} parts must be among {PARTS}, got {unknown}")
    return BiomeLook(**{part: _frozen(_part(entry, part)) for part in PARTS if part in entry})


def _part(entry: Mapping[str, Any], part: str) -> dict[str, Value]:
    """One part's keys and values, each a number or a three-number colour."""
    values = entry[part]
    if not isinstance(values, Mapping):
        raise RuleError(f"{KEY}.{part} must be an object, got {values!r}")
    return {str(key): _value(f"{KEY}.{part}.{key}", value) for key, value in values.items()}


def _value(name: str, value: Any) -> Value:
    """`value` as a number or colour; raises RuleError naming `name` otherwise."""
    # bool is an int in Python, but true/false is not a look value.
    if isinstance(value, int | float) and not isinstance(value, bool):
        return float(value)
    if (
        isinstance(value, list)
        and len(value) == COLOUR_LENGTH
        and all(isinstance(v, int | float) and not isinstance(v, bool) for v in value)
    ):
        return tuple(float(v) for v in value)
    raise RuleError(f"{name} must be a number or {COLOUR_LENGTH} numbers, got {value!r}")


def _as_json(values: Mapping[str, Value]) -> dict[str, Any]:
    """`values` with colours as lists, ready for a JSON manifest."""
    return {
        key: list(value) if isinstance(value, tuple) else value for key, value in values.items()
    }
