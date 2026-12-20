"""Low, Medium and High presets: one JSON config file, loaded and checked (FR-16, FR-17).

Each preset gives LOD distances (`lodOutM`, metres, per top-level kn5 group this
project adds; `lodInM` where a far variant takes over from a near one) and
performance budgets for the written package. The budgets are placeholders until
a reference GPU is chosen (NFR-8); the file says so with `budgetsConfirmed`. The
file is untrusted input: unknown or missing fields, wrong types and negative
numbers are refused with a clear error.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field, replace
from pathlib import Path
from typing import Any

PRESETS_FILE = Path(__file__).resolve().parents[3] / "presets" / "presets.json"
"""The repository's preset config (the toolchain runs from a checkout, like the profiles)."""
PRESET_NAMES = ("low", "medium", "high")
"""Every preset the file must define, cheapest first."""
OWN_GROUP_PREFIX = "polish_"
"""Prefix of every kn5 group this project adds; LODs never touch the editor's nodes."""
MIB = 1024 * 1024
"""Bytes in a mebibyte, for `textureMiB`."""
SIDE_PX_RANGE = (256, 8192)
"""Smallest and largest side a preset may give a baked texture (relief map, bake cap), texels."""
TOP_KEYS = frozenset({"default", "budgetsConfirmed", "note", "presets"})
PRESET_KEYS = frozenset(
    {
        "lodOutM",
        "lodInM",
        "budgets",
        "carReserve",
        "terrainReliefPx",
        "bakeSidePx",
        "scatterDensity",
    }
)
RESERVE_KEYS = {
    "drawnTriangles": "drawn_triangles",
    "drawCalls": "draw_calls",
    "materials": "materials",
}
"""Each car reserve's JSON name and its `CarReserve` field (the budgets it is taken from)."""
BUDGET_KEYS = {
    "drawnTriangles": "drawn_triangles",
    "drawCalls": "draw_calls",
    "materials": "materials",
    "textureMiB": "texture_mib",
    "meshVertices": "mesh_vertices",
    "kn5MiB": "kn5_mib",
    "roadTextureMiB": "road_texture_mib",
}
"""Each budget's JSON name and its `Budgets` field."""


class PresetError(ValueError):
    """The preset file is missing a field, has an unknown one, or a bad value."""


@dataclass(frozen=True)
class Budgets:
    """The most one package may carry, counted over every model it lists."""

    drawn_triangles: int
    """Triangles of the meshes that draw (visible and renderable)."""
    draw_calls: int
    """Meshes that draw: one draw call each, since a kn5 mesh has one material."""
    materials: int
    """Materials over every kn5."""
    texture_mib: int
    """Embedded texture data over every kn5, in MiB (DDS sizes are GPU sizes)."""
    mesh_vertices: int
    """Vertices of the largest mesh that draws."""
    kn5_mib: int
    """Written size of every kn5 together, in MiB (AC1 reads each whole file at load)."""
    road_texture_mib: int
    """The road's wear maps (ambient occlusion, macro normal, maps) over every kn5, in MiB."""

    @property
    def texture_bytes(self) -> int:
        """`texture_mib` in bytes."""
        return self.texture_mib * MIB

    @property
    def kn5_bytes(self) -> int:
        """`kn5_mib` in bytes."""
        return self.kn5_mib * MIB

    @property
    def road_texture_bytes(self) -> int:
        """`road_texture_mib` in bytes."""
        return self.road_texture_mib * MIB


@dataclass(frozen=True)
class CarReserve:
    """What a preset holds back for the cars of a full grid, taken from the track's budget."""

    drawn_triangles: int
    draw_calls: int
    materials: int


@dataclass(frozen=True)
class Preset:
    """One quality level: its LOD distances and its budgets."""

    name: str
    lod_out_m: dict[str, float]
    """Draw distance per top-level group (`polish_*`), metres; 0 means always drawn."""
    budgets: Budgets
    lod_in_m: dict[str, float] = field(default_factory=dict)
    """Distance a group starts drawing, metres (0 when absent): a far, low-detail variant
    (`polish_props_lod1`) starts where its near one's `lodOutM` stops."""
    relief_px: int | None = None
    """Largest side of the terrain's baked relief (normal) map, texels, a power of two;
    the map never passes the terrain paint's own side either. None (a preset made in
    code without one) leaves the terrain's own default."""
    bake_px: int | None = None
    """Largest side of every texture the Blender build bakes (the road's and the terrain's
    slots, tagged normal maps), texels, a power of two; the loader's own largest side
    still caps it. None (a preset made in code without one) leaves only that cap."""
    scatter_density: float = 1.0
    """Share of the scatter's placements this preset keeps, above 0 and at most 1 (1 keeps
    every placement the pack's rules make): Low plants fewer grass tufts, shrubs, rocks and
    trees than High, so the three differ in what stands beside the road, not only in how far
    it draws."""
    car_reserve: CarReserve = CarReserve(0, 0, 0)
    """What the cars of a full grid take of `budgets`; the track may use the rest
    (`track_budgets`). A preset made in code without one reserves nothing."""

    @property
    def track_budgets(self) -> Budgets:
        """`budgets` less the car reserve: what the track's own package may cost."""
        reserve = self.car_reserve
        return replace(
            self.budgets,
            drawn_triangles=max(self.budgets.drawn_triangles - reserve.drawn_triangles, 0),
            draw_calls=max(self.budgets.draw_calls - reserve.draw_calls, 0),
            materials=max(self.budgets.materials - reserve.materials, 0),
        )


@dataclass(frozen=True)
class PresetSet:
    """Every preset in the file, the default one, and whether the budgets are measured."""

    presets: dict[str, Preset]
    default: str
    budgets_confirmed: bool
    note: str

    def get(self, name: str | None = None) -> Preset:
        """The preset called `name` (the default when None); PresetError for an unknown name."""
        wanted = self.default if name is None else name
        if wanted not in self.presets:
            raise PresetError(f"no preset named {wanted!r} (have {', '.join(PRESET_NAMES)})")
        return self.presets[wanted]


def parse_presets(raw: object) -> PresetSet:
    """A preset set from parsed JSON; PresetError naming the first bad field."""
    # Step 1: the top level, exactly the known keys, every preset present.
    top = _exact_keys(raw, TOP_KEYS, "presets file")
    if top["default"] not in PRESET_NAMES:
        raise PresetError(f"default must be one of {', '.join(PRESET_NAMES)}")
    if not isinstance(top["budgetsConfirmed"], bool):
        raise PresetError("budgetsConfirmed must be true or false")
    if not isinstance(top["note"], str) or not top["note"]:
        raise PresetError("note must say where the budgets come from")
    given = _exact_keys(top["presets"], frozenset(PRESET_NAMES), "presets")
    # Step 2: each preset's LOD distances and budgets.
    presets = {name: _preset(name, given[name]) for name in PRESET_NAMES}
    return PresetSet(presets, top["default"], top["budgetsConfirmed"], top["note"])


def _preset(name: str, raw: object) -> Preset:
    """One preset: `polish_*` group distances of 0 or more, and every budget.

    Every `lodInM` group must have a `lodOutM` that is 0 (always) or beyond its `lodInM`.
    """
    # Step 1: draw distances, and where each far variant starts.
    entry = _exact_keys(raw, PRESET_KEYS, name)
    lod_out = _distances(entry["lodOutM"], f"{name}: lodOutM")
    lod_in = _distances(entry["lodInM"], f"{name}: lodInM")
    for group, start in lod_in.items():
        end = lod_out.get(group)
        if end is None or (end != 0 and end <= start):
            raise PresetError(f"{name}: {group} needs a lodOutM of 0 or beyond its lodInM")
    # Step 2: every budget, a whole number.
    budgets = _exact_keys(entry["budgets"], frozenset(BUDGET_KEYS), f"{name}: budgets")
    for key, value in budgets.items():
        _number(value, f"{name}: budgets {key}", whole=True)
    fields = {BUDGET_KEYS[key]: value for key, value in budgets.items()}
    relief_px, bake_px = (
        _side_px(entry, name, "terrainReliefPx"),
        _side_px(entry, name, "bakeSidePx"),
    )
    density = entry["scatterDensity"]
    _number(density, f"{name}: scatterDensity")
    if not 0 < density <= 1:
        raise PresetError(f"{name}: scatterDensity must be above 0 and at most 1")
    reserve = _exact_keys(entry["carReserve"], frozenset(RESERVE_KEYS), f"{name}: carReserve")
    for key, value in reserve.items():
        _number(value, f"{name}: carReserve {key}", whole=True)
    held = CarReserve(**{RESERVE_KEYS[key]: value for key, value in reserve.items()})
    return Preset(
        name, lod_out, Budgets(**fields), lod_in, relief_px, bake_px, float(density), held
    )


def _side_px(entry: dict[str, Any], name: str, key: str) -> int:
    """The preset's texture side `key`: a power of two within `SIDE_PX_RANGE`."""
    value = entry[key]
    _number(value, f"{name}: {key}", whole=True)
    low, high = SIDE_PX_RANGE
    if not low <= value <= high or value & (value - 1):
        raise PresetError(f"{name}: {key} must be a power of two from {low} to {high}")
    return int(value)


def _distances(raw: object, where: str) -> dict[str, float]:
    """Group distances from JSON: `polish_*` names, numbers of 0 or more, as floats."""
    if not isinstance(raw, dict):
        raise PresetError(f"{where} must be a JSON object")
    for group, distance in raw.items():
        if not group.startswith(OWN_GROUP_PREFIX):
            raise PresetError(f"{where} group {group!r} must start {OWN_GROUP_PREFIX}")
        _number(distance, f"{where} {group}")
    return {group: float(distance) for group, distance in raw.items()}


def _number(value: object, where: str, whole: bool = False) -> None:
    """Raises PresetError unless `value` is a number of 0 or more (an integer when `whole`)."""
    kinds = (int,) if whole else (int, float)
    if isinstance(value, bool) or not isinstance(value, kinds) or value < 0:
        kind = "a whole number" if whole else "a number"
        raise PresetError(f"{where} must be {kind} of 0 or more")


def _exact_keys(raw: object, keys: frozenset[str], where: str) -> dict[str, Any]:
    """`raw` as an object with exactly `keys`; PresetError naming a missing or unknown one."""
    if not isinstance(raw, dict):
        raise PresetError(f"{where} must be a JSON object")
    missing, unknown = sorted(keys - raw.keys()), sorted(raw.keys() - keys)
    if missing:
        raise PresetError(f"{where}: missing {', '.join(missing)}")
    if unknown:
        raise PresetError(f"{where}: unknown {', '.join(unknown)}")
    return raw


def load_presets(path: Path = PRESETS_FILE) -> PresetSet:
    """Reads and checks the preset file; PresetError for bad JSON or content."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise PresetError(f"{path.name}: {error}") from error
    return parse_presets(raw)


def default_preset() -> Preset:
    """The repository's default preset (`default` in the preset file)."""
    return load_presets().get()
