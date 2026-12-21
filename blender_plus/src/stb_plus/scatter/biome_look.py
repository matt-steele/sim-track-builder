"""The biome's runtime look: the defaults a scatter pack gives every track.

The look lives in the pack's `pack.json` under `scatter.biomeLook`, with optional parts in the
`.stbg` manifest's own key names: `lawn` (the terrain colour map's `groundLook` keys: patch and
mottle variation, gain and tint), `water` and `foliage` (the manifest's `lighting.water`, which
applies only to a track that has water, and `lighting.foliage`), `grass` (the grass field's
`vegetation.grass.look`, such as straw blade colour and tuft size), `ground` (the ground shader's
`lighting.ground`, such as gravel grain, rock strata relief, far scrub speckle, the ground tint
and which material classes use the shader), `post` (`lighting.post`: tonemap, sky colours, clouds,
glow, grade) and `fog` (`lighting.fog`). Every track built with the pack draws with them, so a
biome looks the same on every track; a track's own `look.ground`, `look.post` and `look.fog` keys
win over the pack's.
The `.stbg` schemas check the key names when the handoff is written.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from types import MappingProxyType
from typing import Any

from stb_plus.scatter.rules import SECTION, RuleError

KEY = "biomeLook"
"""Key of the biome look inside the pack's scatter section."""
PARTS = ("grass", "lawn", "ground", "post", "fog", "water", "foliage")
"""The parts a biome look may have."""
COLOUR_LENGTH = 3
"""A colour value is this many numbers (linear RGB)."""

Value = float | str | tuple[float, ...] | tuple[str, ...]
"""A look value: a number, a word, a linear RGB colour or a list of words."""


def _frozen(values: Mapping[str, Value] | None = None) -> Mapping[str, Value]:
    """A read-only copy of `values` (empty when None)."""
    return MappingProxyType(dict(values or {}))


@dataclass(frozen=True)
class BiomeLook:
    """A pack's runtime look defaults.

    Attributes:
        grass: the grass field's look keys and values; empty when the pack sets none.
        ground: the ground shader's keys and values; empty when the pack sets none.
        post: the `lighting.post` keys and values (exposure_ev is the manifest's own top-level
            field and is kept here too); empty when the pack sets none.
        fog: the `lighting.fog` keys and values; empty when the pack sets none.
        lawn: the `groundLook` keys (camelCase, as the intermediate document spells them);
            empty when the pack sets none.
        water: the `lighting.water` appearance keys (no `level_m`: a pack never adds water,
            it styles the water a track already has); empty when the pack sets none.
        foliage: the `lighting.foliage` keys; empty when the pack sets none.

    """

    grass: Mapping[str, Value] = field(default_factory=_frozen)
    ground: Mapping[str, Value] = field(default_factory=_frozen)
    post: Mapping[str, Value] = field(default_factory=_frozen)
    fog: Mapping[str, Value] = field(default_factory=_frozen)
    lawn: Mapping[str, Value] = field(default_factory=_frozen)
    water: Mapping[str, Value] = field(default_factory=_frozen)
    foliage: Mapping[str, Value] = field(default_factory=_frozen)

    def grass_entry(self) -> dict[str, Any]:
        """The grass look as manifest JSON (colours as lists)."""
        return _as_json(self.grass)

    def ground_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The ground block as manifest JSON: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.ground), **dict(own or {})}

    def post_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The post block as manifest JSON: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.post), **dict(own or {})}

    def fog_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The fog block as manifest JSON: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.fog), **dict(own or {})}

    def lawn_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The `groundLook` block: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.lawn), **dict(own or {})}

    def water_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The water block: the pack's styling under the track's `own`; empty without `own`.

        A pack has no water level, so it never adds water to a track that has none.
        """
        return {**_as_json(self.water), **dict(own)} if own else {}

    def foliage_entry(self, own: Mapping[str, Any] | None = None) -> dict[str, Any]:
        """The foliage block: the pack's keys, then the track's `own` over them."""
        return {**_as_json(self.foliage), **dict(own or {})}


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
    """One part's keys and values: numbers, words, three-number colours or word lists."""
    values = entry[part]
    if not isinstance(values, Mapping):
        raise RuleError(f"{KEY}.{part} must be an object, got {values!r}")
    return {str(key): _value(f"{KEY}.{part}.{key}", value) for key, value in values.items()}


def _value(name: str, value: Any) -> Value:
    """`value` as a number, word, colour or word list; raises RuleError naming `name` otherwise."""
    # bool is an int in Python, but true/false is not a look value.
    if isinstance(value, int | float) and not isinstance(value, bool):
        return float(value)
    if (
        isinstance(value, list)
        and len(value) == COLOUR_LENGTH
        and all(isinstance(v, int | float) and not isinstance(v, bool) for v in value)
    ):
        return tuple(float(v) for v in value)
    if isinstance(value, str):
        return value
    if isinstance(value, list) and value and all(isinstance(v, str) for v in value):
        return tuple(value)
    raise RuleError(
        f"{name} must be a number, a word, a word list or {COLOUR_LENGTH} numbers, got {value!r}"
    )


def _as_json(values: Mapping[str, Value]) -> dict[str, Any]:
    """`values` with colours as lists, ready for a JSON manifest."""
    return {
        key: list(value) if isinstance(value, tuple) else value for key, value in values.items()
    }
