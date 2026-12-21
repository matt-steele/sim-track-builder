"""What the kerbs and barriers draw with: the edges style pack, as stock AC1 materials.

Each material in `EDGE_MATERIALS` names a stock shader and which pack texture fills
each sampler. Kerbs, concrete, steel and tyres use `ksPerPixelNM` (a diffuse and a
normal map); the energy diffusion layers and the urethane sheet are drawn flat
(`ksPerPixel`, diffuse only); the catch fence uses `ksPerPixel` alpha tested, as the
editor's own fence does, so the holes in its chain link are cut out. The kerb and barrier
node groups write UVs in repeats of each material's diffuse tile (`tile_m`), so every texture
keeps its real-world scale; the kn5 ships what they built in the `.blend`, so the
preview and the export cannot drift apart.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path

from stb_plus.core import Material, StylePack, Texture, load_pack

DEFAULT_EDGE_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier2_edges"
"""The edges pack in the repository checkout (docs/decisions/)."""
LICENCE_FOLDER = "LICENSES"
"""Folder of the output package that receives each pack's licence file."""
TEXTURE_PREFIX = "polish_"
"""Prefix of every embedded texture name, so none meets the editor's names."""
TEXTURE_KIND = 1
"""Texture record type the editor writes for every DDS."""
BASE_PROPERTIES = {
    "ksAmbient": 0.6,
    "ksDiffuse": 0.6,
    "ksSpecular": 0.0,
    "ksSpecularEXP": 10.0,
    "ksEmissive": 0.0,
    "ksAlphaRef": 0.0,
}
"""The editor's lighting values, which every edge material starts from."""


@dataclass(frozen=True)
class EdgeMaterial:
    """A stock-shader material: samplers in slot order (sampler, pack role), and settings."""

    shader: str
    samplers: tuple[tuple[str, str], ...]
    properties: dict[str, float] = field(default_factory=dict)
    alpha_tested: bool = False


def _nm(role: str, **properties: float) -> EdgeMaterial:
    """A `ksPerPixelNM` material: the pack's `role` as diffuse and `<role>Normal` as normal."""
    samplers = (("txDiffuse", role), ("txNormal", f"{role}Normal"))
    return EdgeMaterial("ksPerPixelNM", samplers, properties)


def _plain(role: str, **properties: float) -> EdgeMaterial:
    """A `ksPerPixel` material (a diffuse only): the pack's `role` as the diffuse."""
    return EdgeMaterial("ksPerPixel", (("txDiffuse", role),), properties)


EDGE_MATERIALS = {
    "polish_kerb": _nm("kerb", ksSpecular=0.15, ksSpecularEXP=12.0),
    "polish_concrete": _nm("concrete", ksSpecular=0.05),
    "polish_steel": _nm("steel", ksSpecular=0.35, ksSpecularEXP=25.0),
    "polish_tyres": _nm("tyres", ksSpecular=0.05, ksSpecularEXP=6.0),
    "polish_crash": _plain("crash", ksSpecular=0.1, ksSpecularEXP=8.0),
    "polish_standoff": _plain("standoff", ksSpecular=0.1, ksSpecularEXP=8.0),
    "polish_crash_ad": _plain("crashAd", ksSpecular=0.1, ksSpecularEXP=8.0),
    "polish_urethane": _plain("urethane", ksSpecular=0.08, ksSpecularEXP=8.0),
    "polish_fence": EdgeMaterial(
        "ksPerPixel", (("txDiffuse", "fence"),), {"ksSpecular": 0.3, "ksAlphaRef": 0.5}, True
    ),
}
"""Every material an edge mesh may name."""


@dataclass(frozen=True)
class EdgeLook:
    """The pack the edges draw with."""

    pack: StylePack


def default_edge_look() -> EdgeLook:
    """The repository's edges pack. Raises ValueError if the pack is broken."""
    return EdgeLook(load_pack(DEFAULT_EDGE_PACK))


def tile_m(look: EdgeLook, material: str) -> float:
    """Metres per repeat of `material`'s diffuse. Raises KeyError for an unknown material."""
    diffuse_role = EDGE_MATERIALS[material].samplers[0][1]
    return look.pack.textures[diffuse_role].tile_m


def texture_name(look: EdgeLook, role: str) -> str:
    """The embedded name of the pack texture of `role`."""
    return TEXTURE_PREFIX + look.pack.textures[role].file


def edge_textures(look: EdgeLook, materials: list[str]) -> list[Texture]:
    """The textures `materials` sample, each once, in the order first used."""
    roles = dict.fromkeys(role for m in materials for _, role in EDGE_MATERIALS[m].samplers)
    return [
        Texture(TEXTURE_KIND, texture_name(look, role), look.pack.textures[role].data)
        for role in roles
    ]


def edge_material(look: EdgeLook, name: str) -> Material:
    """The kn5 material `name` of `EDGE_MATERIALS`, its samplers naming embedded textures."""
    spec = EDGE_MATERIALS[name]
    return Material(
        name=name,
        shader=spec.shader,
        blend_mode=0,
        alpha_tested=spec.alpha_tested,
        depth_mode=0,
        properties=BASE_PROPERTIES | spec.properties,
        samplers={sampler: texture_name(look, role) for sampler, role in spec.samplers},
        sampler_slots={sampler: slot for slot, (sampler, _) in enumerate(spec.samplers)},
    )


def edge_licence_files(look: EdgeLook) -> dict[str, bytes]:
    """Package-relative path and bytes of the edges pack's licence."""
    return {f"{LICENCE_FOLDER}/{look.pack.name}.txt": look.pack.licence_text.encode("utf-8")}
