"""The library's material catalogue: recipes on stock AC1 shaders, read and checked.

`assets/library/catalogue.json` lists materials a build may use. Each names a stock
shader from `SHADERS`, fills every sampler that shader reads from a library pack's
texture (by pack and role) or a flat colour, and sets every setting the shader takes.
`catalogue_problems` proves all of that without loading a texture, so the check is fast
enough for every CI run; `load_catalogue` returns the typed catalogue or refuses it.
"""

from __future__ import annotations

import json
import math
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Any, TypeGuard

from stb_plus.core import MANIFEST
from stb_plus.library.shaders import ALPHA_SHADERS, SHADERS, ShaderSpec
from stb_plus.library.signs import GENERATED

LIBRARY_DIR = Path(__file__).resolve().parents[3] / "assets" / "library"
"""The library in the repository checkout."""
CATALOGUE = "catalogue.json"
"""The catalogue file inside the library folder."""
PACKS = "packs"
"""Folder of the library's style packs, inside the library folder."""
STYLE_PACKS = "packs"
"""Folder of the repository's shared style packs, beside the library folder."""
PACK_KEYS = (("pack", False), ("stylePack", True))
"""Source keys naming a pack: a library pack, or a shared style pack (True)."""
CATALOGUE_VERSION = 1
"""The catalogue format this code reads."""
ANY_REGION = "any"
"""Region tag of a material that suits every region."""
FLAT_CHANNELS = 4
"""Channels of a flat colour: red, green, blue, alpha, each 0 to 255."""
ALPHA_FORMAT = "BC3"
"""Texture format that keeps alpha (BC1 drops it)."""

TRACK_TEXTURES = frozenset({"macro", "mask"})
"""Per-track textures a stage bakes (macro colour with AO and wear, multilayer weights)."""
ALPHA_OK = frozenset({None, ALPHA_FORMAT})
"""Diffuse formats an alpha shader accepts: a BC3 texture or a flat colour (None)."""
MAX_CHANNEL = 255
"""Largest value of one channel of a flat colour."""
DIFFUSE = "txDiffuse"
"""The sampler holding a material's colour (and, for an atlas, its cells)."""
SINGLE_CELL = (1, 1)
"""Atlas grid of a texture that is one image."""

Roles = Callable[[str, bool], dict[str, str] | None]
"""Looks up a pack by name (shared style pack when True): format by role, None if missing."""


@dataclass(frozen=True)
class SamplerSource:
    """Where one sampler's texture comes from: a pack role, a flat colour or a track texture.

    `track` names a per-track texture the integrating stage bakes (`TRACK_TEXTURES`);
    `generated` names a texture the library draws (`GENERATED`).
    """

    pack: str | None = None
    role: str | None = None
    flat: tuple[int, ...] | None = None
    track: str | None = None
    generated: str | None = None
    style_pack: str | None = None


@dataclass(frozen=True)
class LibraryMaterial:
    """One catalogue material: what it is for, its shader, samplers and settings.

    `tile_m` is the real-world size in metres that one repeat of its detail covers.
    """

    id: str
    description: str
    use: str
    shader: str
    regions: tuple[str, ...]
    tile_m: float
    samplers: dict[str, SamplerSource]
    properties: dict[str, float]


@dataclass(frozen=True)
class Catalogue:
    """The loaded catalogue: the library folder, its region names and its materials by id."""

    root: Path
    regions: tuple[str, ...]
    materials: dict[str, LibraryMaterial]

    def for_region(self, region: str) -> tuple[LibraryMaterial, ...]:
        """Materials tagged with `region` or with the any-region tag, in catalogue order."""
        return tuple(m for m in self.materials.values() if {region, ANY_REGION} & set(m.regions))

    def pack_folder(self, name: str) -> Path:
        """Folder of the library pack `name` (whether or not it exists)."""
        return self.root / PACKS / name

    def style_pack_folder(self, name: str) -> Path:
        """Folder of the shared style pack `name`, beside the library (whether or not it exists)."""
        return self.root.parent / STYLE_PACKS / name

    def grid_of(self, material_id: str) -> tuple[int, int]:
        """Atlas cells (columns, rows) of a material's diffuse: (1, 1) unless a generated atlas.

        Raises KeyError for an unknown material id.
        """
        source = self.materials[material_id].samplers.get(DIFFUSE)
        if source is None or source.generated is None:
            return SINGLE_CELL
        return GENERATED[source.generated].grid


def pack_roles(root: Path) -> Roles:
    """A cached lookup of the packs under `root/packs` (or, shared, beside `root`)."""
    cache: dict[tuple[str, bool], dict[str, str] | None] = {}

    def roles(name: str, shared: bool) -> dict[str, str] | None:
        # Step 1: read each manifest once; an unreadable one counts as no pack.
        folder = root.parent / STYLE_PACKS if shared else root / PACKS
        if (name, shared) not in cache:
            try:
                manifest = json.loads((folder / name / MANIFEST).read_text("utf-8"))
                textures = manifest.get("textures", [])
                cache[name, shared] = {t.get("role", ""): t.get("format", "") for t in textures}
            except (OSError, ValueError, AttributeError):
                cache[name, shared] = None
        return cache[name, shared]

    return roles


def catalogue_problems(root: Path = LIBRARY_DIR) -> list[str]:
    """Everything wrong with the catalogue in `root`; empty when every material may ship."""
    # Step 1: the file reads and has the expected shape.
    try:
        raw = json.loads((root / CATALOGUE).read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        return [f"no readable {CATALOGUE} ({error})"]
    if not isinstance(raw, dict) or raw.get("version") != CATALOGUE_VERSION:
        return [f"{CATALOGUE}: expected an object with version {CATALOGUE_VERSION}"]
    regions = raw.get("regions")
    materials = raw.get("materials")
    if not _strings(regions) or not isinstance(materials, list):
        return [f"{CATALOGUE}: needs a list of region names and a list of materials"]
    # Step 2: each material on its own, then ids across them.
    roles = pack_roles(root)
    problems = []
    seen: set[str] = set()
    for index, material in enumerate(materials):
        name = material.get("id") if isinstance(material, dict) else None
        where = name if isinstance(name, str) and name else f"materials[{index}]"
        if where in seen:
            problems.append(f"{where}: id is used twice")
        seen.add(where)
        problems += [f"{where}: {p}" for p in material_problems(material, regions, roles)]
    return problems


def material_problems(raw: object, regions: list[str], roles: Roles) -> list[str]:
    """Problems of one raw material entry against the region names and the packs."""
    # Step 1: the plain fields.
    if not isinstance(raw, dict):
        return ["is not an object"]
    problems = [f"needs a text {key}" for key in ("id", "description", "use") if not raw.get(key)]
    tags = raw.get("regions")
    if not _strings(tags) or not set(tags) <= {*regions, ANY_REGION}:
        problems.append(f"regions {tags!r} are not among {regions} or {ANY_REGION!r}")
    if not _positive(raw.get("tileM")):
        problems.append("tileM must be a positive number")
    # Step 2: the shader, then what it reads.
    spec = SHADERS.get(str(raw.get("shader")))
    if spec is None:
        return [*problems, f"shader {raw.get('shader')!r} is not a library shader"]
    alpha = raw["shader"] in ALPHA_SHADERS
    problems += sampler_problems(raw.get("samplers"), spec, roles, alpha)
    problems += property_problems(raw.get("properties"), spec)
    return problems


def sampler_problems(raw: object, spec: ShaderSpec, roles: Roles, alpha: bool) -> list[str]:
    """Problems of a material's samplers: exactly the shader's, each with a valid source.

    With `alpha`, a diffuse from a pack must keep alpha (BC3).
    """
    if not isinstance(raw, dict) or set(raw) != set(spec.samplers):
        got = sorted(raw) if isinstance(raw, dict) else raw
        return [f"samplers {got!r} must be exactly {list(spec.samplers)}"]
    problems = []
    for sampler, source in raw.items():
        found = source_problem(source, roles)
        if found:
            problems.append(f"{sampler}: {found}")
        elif alpha and sampler == "txDiffuse" and pack_format(source, roles) not in ALPHA_OK:
            problems.append(f"{sampler}: an alpha shader needs a {ALPHA_FORMAT} texture")
    return problems


def source_problem(raw: object, roles: Roles) -> str | None:
    """Why one sampler source is invalid, or None.

    Valid: a library or shared style pack role that exists, a flat RGBA colour, a
    per-track texture name, or a generated texture's name.
    """
    for kind, known in (("track", TRACK_TEXTURES), ("generated", GENERATED)):
        if isinstance(raw, dict) and set(raw) == {kind}:
            return (
                None
                if raw[kind] in known
                else f"{kind} {raw[kind]!r} is not one of {sorted(known)}"
            )
    if isinstance(raw, dict) and set(raw) == {"flat"}:
        flat = raw["flat"]
        valid = isinstance(flat, list) and len(flat) == FLAT_CHANNELS
        if valid and all(isinstance(v, int) and 0 <= v <= MAX_CHANNEL for v in flat):
            return None
        return f"flat {flat!r} must be {FLAT_CHANNELS} whole numbers from 0 to {MAX_CHANNEL}"
    for key, shared in PACK_KEYS:
        if isinstance(raw, dict) and set(raw) == {key, "role"}:
            found = roles(str(raw[key]), shared)
            if found is None:
                return f"{key} {raw[key]!r} does not exist"
            missing = f"{key} {raw[key]!r} has no role {raw['role']!r}"
            return None if raw["role"] in found else missing
    return (
        f"{raw!r} must be {{'pack' or 'stylePack', 'role'}}, {{'flat'}}, {{'track'}} "
        "or {'generated'}"
    )


def pack_format(source: dict[str, Any], roles: Roles) -> str | None:
    """Texture format of a valid pack or generated source; None for a flat or track one."""
    if "generated" in source:
        return GENERATED[source["generated"]].format
    for key, shared in PACK_KEYS:
        if key in source:
            found = roles(str(source[key]), shared)
            return None if found is None else found.get(str(source["role"]))
    return None


def property_problems(raw: object, spec: ShaderSpec) -> list[str]:
    """Problems of a material's settings: exactly the shader's, each a finite number."""
    if not isinstance(raw, dict) or set(raw) != set(spec.properties):
        got = sorted(raw) if isinstance(raw, dict) else raw
        return [f"properties {got!r} must be exactly {list(spec.properties)}"]
    return [f"{key} must be a finite number" for key, value in raw.items() if not _finite(value)]


def load_catalogue(root: Path = LIBRARY_DIR) -> Catalogue:
    """The catalogue in `root`. Raises ValueError listing its problems if it may not ship."""
    problems = catalogue_problems(root)
    if problems:
        raise ValueError("; ".join(problems))
    raw: dict[str, Any] = json.loads((root / CATALOGUE).read_text(encoding="utf-8"))
    materials = {m["id"]: _material(m) for m in raw["materials"]}
    return Catalogue(root, tuple(raw["regions"]), materials)


def _material(raw: dict[str, Any]) -> LibraryMaterial:
    """The typed form of a raw material entry that passed `material_problems`."""
    samplers = {
        name: SamplerSource(
            source.get("pack"),
            source.get("role"),
            tuple(source["flat"]) if "flat" in source else None,
            source.get("track"),
            source.get("generated"),
            source.get("stylePack"),
        )
        for name, source in raw["samplers"].items()
    }
    properties = {key: float(value) for key, value in raw["properties"].items()}
    return LibraryMaterial(
        raw["id"], raw["description"], raw["use"], raw["shader"], tuple(raw["regions"]),
        float(raw["tileM"]), samplers, properties,
    )  # fmt: skip


def _strings(value: object) -> TypeGuard[list[str]]:
    """True for a non-empty list of non-empty strings."""
    return isinstance(value, list) and bool(value) and all(isinstance(v, str) and v for v in value)


def _finite(value: object) -> bool:
    """True for an int or float (not a bool) that is finite."""
    return isinstance(value, int | float) and not isinstance(value, bool) and math.isfinite(value)


def _positive(value: object) -> bool:
    """True for a finite number above zero."""
    return _finite(value) and float(value) > 0  # type: ignore[arg-type]
