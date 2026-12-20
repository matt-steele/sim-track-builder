"""The scatter pack: a style pack whose manifest also carries the scatter rules.

The pack is checked like every other (licence, listed files, checksums) by
`stb_plus.core.load_pack`; the rules come from the same `pack.json`, and the models
the rules name (scanned rocks, foliage cards as OBJ) are the pack's own `models`.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field, replace
from pathlib import Path

import numpy as np

from stb_plus.core import MANIFEST, StylePack, load_pack
from stb_plus.scatter.biome_look import BiomeLook, biome_look_from
from stb_plus.scatter.decal_rules import DecalSettings, decals_from
from stb_plus.scatter.looks import ScatterLook, looks_from
from stb_plus.scatter.models import read_obj
from stb_plus.scatter.region import REGION_KEY, region_from
from stb_plus.scatter.rules import (
    MODEL_SHAPE,
    RuleError,
    ScatterRule,
    ScatterSettings,
    settings_from,
)
from stb_plus.scatter.shapes import Shape, make_shape

DEFAULT_PACK = Path(__file__).resolve().parents[3] / "assets" / "packs" / "tier2_scatter_desert"
"""The desert scatter pack in the repository checkout."""


@dataclass(frozen=True)
class ScatterPack:
    """A loaded scatter pack: its textures, models and licence, its rules and its looks.

    `replaces_trees` says the editor's tree cards are hidden for the pack's band trees.
    `decals` are the rules for the flat ground dressing round stamped objects; None
    when the pack has none. `biome_look` holds the runtime grass and ground defaults every
    track built with the pack draws with (empty when the pack sets none).
    """

    style: StylePack
    settings: ScatterSettings
    looks: dict[str, ScatterLook] = field(default_factory=dict)
    replaces_trees: bool = False
    decals: DecalSettings | None = None
    biome_look: BiomeLook = field(default_factory=BiomeLook)

    def tile_m(self, texture: str) -> float:
        """Metres per repeat of the texture with role `texture`."""
        return self.style.textures[texture].tile_m

    def shapes(self, rule: ScatterRule) -> list[Shape]:
        """The variants of `rule`: its pack models, or its procedural shape's variants."""
        if rule.shape == MODEL_SHAPE:
            return [read_obj(self.style.models[name].decode("utf-8")) for name in rule.models]
        return [make_shape(rule.shape, v, self.tile_m(rule.texture)) for v in range(rule.variants)]


def load_scatter_pack(folder: Path = DEFAULT_PACK) -> ScatterPack:
    """The scatter pack in `folder`.

    Raises ValueError when the pack may not ship, and RuleError (a ValueError) when
    its rules or looks are bad or name a texture or model the pack does not have.
    """
    style = load_pack(folder)
    manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    settings, looks = settings_from(manifest), looks_from(manifest)
    decals = decals_from(manifest)
    wanted = {r.texture for r in settings.rules} | {k.normal for k in looks.values() if k.normal}
    if decals is not None:
        wanted.add(decals.texture)
        if decals.texture not in looks:
            raise RuleError(f"decals draw with {decals.texture!r}, which has no look")
    missing = sorted(wanted - set(style.textures))
    if missing:
        raise RuleError(f"rules name textures the pack lacks: {missing}")
    absent = sorted({m for r in settings.rules for m in r.models} - set(style.models))
    if absent:
        raise RuleError(f"rules name models the pack lacks: {absent}")
    trees = REGION_KEY in manifest and region_from(manifest).replaces_trees
    pack = ScatterPack(style, settings, looks, trees, decals, biome_look_from(manifest))
    rules = tuple(_with_radii(rule, pack.shapes(rule)) for rule in settings.rules)
    return replace(pack, settings=replace(settings, rules=rules))


def _with_radii(rule: ScatterRule, shapes: list[Shape]) -> ScatterRule:
    """`rule` with each model variant's plan radius at scale 1; procedural rules unchanged.

    A scanned model's footprint is its own size, so the placement and the output
    check agree without a hand-set radius to keep in step with the meshes.
    """
    if rule.shape != MODEL_SHAPE:
        return rule
    radii = tuple(float(np.linalg.norm(s.positions[:, [0, 2]], axis=1).max()) for s in shapes)
    return replace(rule, radii=radii)
