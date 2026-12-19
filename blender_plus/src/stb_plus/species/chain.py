"""Species: each vegetation model of a scatter pack with its LOD chain and impostor.

A species is one plant model (`tree_a`, `grass_c`, ...) of one region's pack. Its
chain runs from the pack's own near mesh, to the far card (`scatter.far_card`, when
the model has a cheaper one), to an impostor quad baked from the near mesh. The
switch distances come from the pack's rule for the kind, so Godot draws what the
kn5 draws, out to the impostor's own range. The grass blade (`blade.py`) is a
species of its own, shared by every grass region.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.core import decode_dds
from stb_plus.scatter import ScatterPack, ScatterRule, Shape, far_card
from stb_plus.species.blade import BLADE_SEGMENTS, grass_blade

VEGETATION_TEXTURES = ("tree", "shrub", "grass")
"""Texture roles of the vegetation rules; rocks are not species here."""
IMPOSTOR_CULL_M = 2500.0
"""Distance an impostor stops drawing at, metres (a forest seen across a valley)."""
BLADE_ID = "grass_blade"
"""The species id of the grass blade asset."""
BLADE_SWITCH_M = (25.0, 60.0)
"""Where a blade drops to its second LOD and where it stops drawing, metres."""


@dataclass(frozen=True)
class Lod:
    """One mesh of a chain: it draws from `from_m` out to the next one's `from_m`."""

    shape: Shape
    from_m: float


@dataclass(frozen=True)
class Species:
    """A plant with its meshes and impostor.

    Attributes:
        id: unique id, `<region>_<model>` (lower case, letters, digits and underscores).
        kind: the pack rule it belongs to (tree, shrub, grass, understory).
        material: name of its glTF material (the manifest maps it to a package material).
        texture: its diffuse texture as RGBA uint8, or None for the blade (no impostor).
        lods: the mesh chain, best first; `from_m` of the first is 0.
        impostor_from_m: where the impostor takes over, or None when it has none.
        cull_m: where the species stops drawing.
        scale: (smallest, largest) uniform scale the scatter gives it.

    """

    id: str
    kind: str
    material: str
    texture: np.ndarray | None
    lods: tuple[Lod, ...]
    impostor_from_m: float | None
    cull_m: float
    scale: tuple[float, float]


def region_species(pack: ScatterPack, region: str) -> list[Species]:
    """The vegetation species of `pack`, one per distinct model of its tree, shrub and grass rules.

    Two rules that share a model (the understory reuses the shrubs) give one species.
    """
    found: dict[str, Species] = {}
    for rule in pack.settings.rules:
        if rule.texture not in VEGETATION_TEXTURES:
            continue
        texture = decode_dds(pack.style.textures[rule.texture].data)[0]
        for model, shape in zip(rule.models, pack.shapes(rule), strict=True):
            found.setdefault(
                f"{region}_{model}", _species(f"{region}_{model}", rule, shape, texture)
            )
    return list(found.values())


def _species(name: str, rule: ScatterRule, near: Shape, texture: np.ndarray) -> Species:
    """The species of one model: its near mesh, its far card if cheaper, and the impostor."""
    # Step 1: the far card, when the rule asks for far cards and the model has a cheaper one.
    far = far_card(near)
    has_far = rule.far_lod_out_m > 0.0 and len(far.triangles) < len(near.triangles)
    lods = [Lod(near, 0.0)]
    if has_far:
        lods.append(Lod(far, rule.lod_out_m))
    # Step 2: the impostor takes over where the last mesh would stop drawing.
    handover = rule.far_lod_out_m if has_far else rule.lod_out_m
    return Species(
        name, rule.kind, rule.texture, texture, tuple(lods), handover, IMPOSTOR_CULL_M, rule.scale
    )


def blade_species() -> Species:
    """The grass blade asset: a LOD chain of two strips, no impostor."""
    lods = tuple(
        Lod(grass_blade(n), 0.0 if i == 0 else BLADE_SWITCH_M[0])
        for i, n in enumerate(BLADE_SEGMENTS)
    )
    return Species(
        BLADE_ID, "grass", "grass_blade", None, lods, None, BLADE_SWITCH_M[1], (0.8, 1.4)
    )
