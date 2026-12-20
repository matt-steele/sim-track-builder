"""kn5 materials as material intent: a class, map slots and a few numbers.

The runtime owns the shaders, so a material ships what it is for (`class`), the pictures
it uses by slot (`maps`) and the numbers that tune them (`params`). Multilayer road and
terrain samplers (masks, per-channel details) have no intent slot yet and are left out;
the diffuse picture, roughness, emission and alpha cutoff carry over.
"""

from __future__ import annotations

import json
from typing import Any

from stb_plus.core import FormatError, Material, Texture, decode_dds
from stb_plus.stbg.constants import (
    DEFAULT_ROUGHNESS,
    GENERIC_CLASS,
    GROUND_NAME_WORDS,
    GROUND_SHADER_PARAMS,
    MATERIAL_CLASS_WORDS,
    SAMPLER_SLOTS,
)
from stb_plus.stbg.names import safe_name, unique
from stb_plus.stbg.textures import TextureFiles

SPECULAR = "ksSpecular"
"""kn5 property that gives the roughness."""
EMISSIVE = "ksEmissive"
"""kn5 property that gives the emission strength."""
ALPHA_REF = "ksAlphaRef"
"""kn5 property that gives the alpha cutoff of an alpha-tested material."""
MULT_R = "multR"
"""kn5 multilayer property: repeats per metre of the first detail layer."""
MAGIC_MULT = "magicMult"
"""kn5 multilayer property: brightness of the layer mix."""
DETAIL_NM_MULT = "detailNMMult"
"""kn5 multilayer property: repeats of the detail normal map over the mesh UV."""
DEFAULT_DETAIL_SCALE = 0.25
"""Detail repeats per metre for a material that has a detail map but no `multR` (the polished
road's `polish_asphalt`, one tile every 4 m). Without it the runtime would show the AO map as
the whole road colour and ignore the detail."""
PARAM_DECIMALS = 3
"""Decimals kept for the multilayer numbers: a kn5 stores them as 32-bit floats, so the same
number read from the scene and from the written kn5 differs in the seventh digit."""
PLACEHOLDER_MAX_PX = 8
"""A texture this small or smaller is an AC helper (flat normal, mask), not a picture."""


def is_placeholder(texture: Texture) -> bool:
    """True for a tiny helper texture (a 4x4 flat normal or mask) that carries no picture.

    A DDS this tool cannot decode is not called a placeholder: `texture_png` reports it.
    """
    try:
        top = decode_dds(texture.data)[0]
    except FormatError:
        return False
    return bool(max(top.shape[0], top.shape[1]) <= PLACEHOLDER_MAX_PX)


def material_class(name: str) -> str:
    """The material class a kn5 material's name suggests, `generic` when it suggests none."""
    lowered = name.lower()
    for word, kind in MATERIAL_CLASS_WORDS:
        if word in lowered:
            return kind
    return GENERIC_CLASS


def material_params(material: Material) -> dict[str, float]:
    """The numbers that carry over: roughness, and emission and alpha cutoff when used."""
    specular = float(material.properties.get(SPECULAR, 0.0))
    params = {"roughness": round(min(max(DEFAULT_ROUGHNESS - specular, 0.0), 1.0), 6)}
    emission = float(material.properties.get(EMISSIVE, 0.0))
    if emission > 0.0:
        params["emission"] = round(emission, 6)
    if material.alpha_tested:
        params["alpha_cutoff"] = round(float(material.properties.get(ALPHA_REF, 0.5)), 6)
    # A multilayer material tiles its detail in world space: carry the repeats per metre
    # (multR), the brightness of the mix and the detail normal's tiling over the UV.
    if MULT_R in material.properties:
        params["detail_scale"] = round(float(material.properties[MULT_R]), PARAM_DECIMALS)
        params["detail_magic"] = round(
            float(material.properties.get(MAGIC_MULT, 1.0)), PARAM_DECIMALS
        )
        normal_scale = float(material.properties.get(DETAIL_NM_MULT, 1.0))
        params["detail_normal_scale"] = round(normal_scale, PARAM_DECIMALS)
    # Far relief hills carry the ground shader's tiling, which is what selects that shader.
    if any(word in material.name.lower() for word in GROUND_NAME_WORDS):
        params.update(GROUND_SHADER_PARAMS)
    return params


def material_intent(
    material: Material, textures: dict[str, Texture], files: TextureFiles, ident: str
) -> dict[str, Any]:
    """The manifest material for a kn5 material, its textures added to `files`.

    `textures` maps a texture name to the kn5's texture. A sampler naming a texture the
    kn5 does not hold raises ValueError (a broken kn5 would otherwise lose a map silently).
    """
    # Step 1: pick the pictures this material really uses (a tiny helper is no picture).
    pictures: dict[str, Texture] = {}
    for sampler, slot in SAMPLER_SLOTS.items():
        name = material.samplers.get(sampler)
        if name is None:
            continue
        if name not in textures:
            raise ValueError(f"material {material.name!r} uses missing texture {name!r}")
        if is_placeholder(textures[name]):
            continue
        pictures[slot] = textures[name]
    params = material_params(material)
    # Step 2: a detail map with no tiling of its own gets the default, so the runtime tiles
    # it in world space. Its normal map tiles over the mesh UV by a number the kn5 does not
    # carry, so it is left out rather than stretched along the road, and never written.
    if "detail_albedo" in pictures and "detail_scale" not in params:
        params["detail_scale"] = DEFAULT_DETAIL_SCALE
        pictures.pop("detail_normal", None)
    # Step 3: write only the pictures that stay in the material.
    maps = {slot: files.add(texture) for slot, texture in pictures.items()}
    return {
        "id": ident,
        "class": material_class(material.name),
        "maps": maps,
        "params": params,
    }


class MaterialTable:
    """The handoff's materials: one entry per distinct intent, ids unique and package safe."""

    def __init__(self, files: TextureFiles) -> None:
        """An empty table whose textures go to `files`."""
        self.files = files
        self.items: dict[str, dict[str, Any]] = {}
        self._by_content: dict[tuple[str, str], str] = {}

    def resolve(self, material: Material, textures: dict[str, Texture]) -> str:
        """The manifest id of a kn5 material, adding it the first time its intent is seen.

        Two kn5 materials of the same name and the same intent share one id; the same
        name with a different intent gets a numbered id.
        """
        intent = material_intent(material, textures, self.files, "")
        content = (safe_name(material.name), json.dumps(intent, sort_keys=True))
        known = self._by_content.get(content)
        if known is not None:
            return known
        ident = unique(content[0], self.items)
        self.items[ident] = intent | {"id": ident}
        self._by_content[content] = ident
        return ident
