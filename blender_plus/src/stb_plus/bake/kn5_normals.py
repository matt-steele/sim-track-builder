"""Handing baked normal maps to the kn5's materials (FR-33).

A normal map baked from high-resolution geometry (`blender.bake_normals`) ships as
the `txNormal` texture of the low mesh's kn5 material. Only a material whose stock
shader reads a normal map (it has a `txNormal` sampler) can take one; the others
are named, so the build report says which detail did not reach the game.
"""

from __future__ import annotations

from dataclasses import replace

import numpy as np

from stb_plus.bake.ac_textures import ac_map
from stb_plus.core import Kn5, Texture, encode_dds

NORMAL_SAMPLER = "txNormal"
"""The sampler every normal-mapped stock shader reads its normal map from."""
NORMAL_TEXTURE = "polish_{}_nm.dds"
"""Name of a material's baked normal map in the kn5, by material name."""
TEXTURE_KIND = 1
"""The kn5's kind of an embedded texture."""


def with_normals(
    kn5: Kn5, maps: dict[str, np.ndarray], limit: int | None = None
) -> tuple[Kn5, list[str]]:
    """`kn5` with each baked map as its material's `txNormal`; also the materials served.

    `maps` holds uint8 (side, side, 3) tangent-space maps by kn5 material name, first
    row at v = 0, at the scene's resolution: each is reduced to the kn5's side (the loader's
    and the preset's `limit`). A material not in this kn5, or without a `txNormal` sampler, is
    passed over. A normal map they pointed at that no material reads any more is left out.
    """
    served = [m.name for m in kn5.materials if m.name in maps and NORMAL_SAMPLER in m.samplers]
    if not served:
        return kn5, []
    # Step 2: their sampler points at the baked map, which joins the textures.
    materials = tuple(
        replace(m, samplers=m.samplers | {NORMAL_SAMPLER: NORMAL_TEXTURE.format(m.name)})
        if m.name in served
        else m
        for m in kn5.materials
    )
    baked = {
        NORMAL_TEXTURE.format(name): encode_dds(
            np.ascontiguousarray(ac_map(maps[name], limit)), "BC1"
        )
        for name in served
    }
    # Step 3: a map they pointed at before goes, unless another material still reads it.
    read = {name for m in materials for name in m.samplers.values()}
    old = {m.samplers[NORMAL_SAMPLER] for m in kn5.materials if m.name in served}
    gone = (old - read) | set(baked)
    kept = [t for t in kn5.textures if t.name not in gone]
    fresh = [Texture(TEXTURE_KIND, name, data) for name, data in baked.items()]
    return replace(kn5, textures=(*kept, *fresh), materials=materials), served


def models_with_normals(
    models: list[tuple[str, Kn5]], maps: dict[str, np.ndarray], limit: int | None = None
) -> tuple[list[tuple[str, Kn5]], list[str]]:
    """Every (file, kn5) of a package `with_normals`; also the materials served, sorted.

    A material served in several kn5 files is named once. No maps changes nothing.
    """
    if not maps:
        return models, []
    done, served = [], set()
    for file, kn5 in models:
        served_kn5, names = with_normals(kn5, maps, limit)
        done.append((file, served_kn5))
        served.update(names)
    return done, sorted(served)
