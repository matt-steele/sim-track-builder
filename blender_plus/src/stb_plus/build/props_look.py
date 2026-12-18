"""What the placed props draw with: kn5 materials and textures from the library catalogue.

Each catalogue material the props use becomes one stock-shader kn5 material
(`polish_props_<id>`), with exactly the shader's samplers in slot order. Its
textures come from where the catalogue says: a library pack's DDS, a shared style
pack's DDS, a generated sign texture or a flat colour (a tiny 4 by 4 DDS). A
texture is named by its source, so materials sharing one (concrete, steel) embed
it once. Every pack used brings its licence file into the package.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np

from stb_plus.build.road_look import LICENCE_FOLDER, TEXTURE_KIND
from stb_plus.core import MANIFEST, Material, Texture, encode_dds
from stb_plus.library import ALPHA_SHADERS, GENERATED, SHADERS, Catalogue, SamplerSource
from stb_plus.props import PropsBuild

MATERIAL_FORMAT = "polish_props_{}"
"""kn5 material name per catalogue material id."""
PACK_TEXTURE = "polish_lib_{}_{}.dds"
"""Embedded texture name of a pack texture: pack, role."""
FLAT_TEXTURE = "polish_lib_flat_{:02x}{:02x}{:02x}{:02x}.dds"
"""Embedded texture name of a flat colour: RGBA in hex."""
GENERATED_TEXTURE = "polish_lib_sign_{}.dds"
"""Embedded texture name of a generated sign texture."""
FLAT_PX = 4
"""Side of a flat colour's texture: one compression block (dev bible: flat fills)."""
ALPHA_BLEND = 1
"""kn5 blend mode of a material that blends by the diffuse's alpha."""
BLENDED_SHADER = "ksPerPixelAlpha"
"""The alpha shader that blends (decals) rather than cutting out by alpha test."""
DEPTH_NO_WRITE = 1
"""kn5 depth mode that tests depth but never writes it: a decal hides nothing behind it."""


def blended(material: Material) -> bool:
    """Whether a kn5 material blends by alpha without a test (a decal, drawn transparent)."""
    return material.blend_mode == ALPHA_BLEND and not material.alpha_tested


@dataclass
class PropsLook:
    """The props' kn5 materials and textures, and the licences of the packs they use.

    Attributes:
        materials: kn5 materials in first-use order.
        index: position in `materials` per catalogue id.
        textures: embedded textures in first-use order, by name.
        licences: package-relative licence paths and bytes.

    """

    materials: list[Material] = field(default_factory=list)
    index: dict[str, int] = field(default_factory=dict)
    textures: dict[str, Texture] = field(default_factory=dict)
    licences: dict[str, bytes] = field(default_factory=dict)

    def material(self, material_id: str) -> Material:
        """The kn5 material of a catalogue material id."""
        return self.materials[self.index[material_id]]

    def diffuse(self, material_id: str) -> bytes:
        """The DDS bytes of a catalogue material's diffuse texture."""
        name = self.materials[self.index[material_id]].samplers["txDiffuse"]
        return self.textures[name].data


def props_look(props: PropsBuild) -> PropsLook:
    """Materials and textures for every catalogue material the merged props use."""
    look = PropsLook()
    for material_id in dict.fromkeys(mesh.material for mesh in props.meshes):
        material = props.catalogue.materials[material_id]
        samplers = {}
        for sampler, source in material.samplers.items():
            texture = resolve(props.catalogue, source, look.licences)
            look.textures.setdefault(texture.name, texture)
            samplers[sampler] = texture.name
        alpha, decal = material.shader in ALPHA_SHADERS, material.shader == BLENDED_SHADER
        look.index[material_id] = len(look.materials)
        look.materials.append(
            Material(
                name=MATERIAL_FORMAT.format(material_id),
                shader=material.shader,
                blend_mode=ALPHA_BLEND if alpha else 0,
                alpha_tested=alpha and not decal,
                depth_mode=DEPTH_NO_WRITE if decal else 0,
                properties=dict(material.properties),
                samplers=samplers,
                sampler_slots={s: i for i, s in enumerate(SHADERS[material.shader].samplers)},
            )
        )
    return look


def resolve(catalogue: Catalogue, source: SamplerSource, licences: dict[str, bytes]) -> Texture:
    """The texture a sampler source names; a pack's licence is added to `licences`.

    Raises ValueError for a per-track source (props have none) or an unknown kind.
    """
    if source.flat is not None:
        r, g, b, a = source.flat
        pixels = np.full((FLAT_PX, FLAT_PX, 4), source.flat, dtype=np.uint8)
        fmt = "BC1" if a == 255 else "BC3"
        return Texture(TEXTURE_KIND, FLAT_TEXTURE.format(r, g, b, a), encode_dds(pixels, fmt))
    if source.generated is not None:
        data = GENERATED[source.generated].build()
        return Texture(TEXTURE_KIND, GENERATED_TEXTURE.format(source.generated), data)
    for name, folder in (
        (source.pack, catalogue.pack_folder),
        (source.style_pack, catalogue.style_pack_folder),
    ):
        if name is not None and source.role is not None:
            data, licence = pack_texture(folder(name), source.role)
            licences[f"{LICENCE_FOLDER}/{name}.txt"] = licence
            return Texture(TEXTURE_KIND, PACK_TEXTURE.format(name, source.role), data)
    raise ValueError(f"props cannot draw sampler source {source}")


def pack_texture(folder: Path, role: str) -> tuple[bytes, bytes]:
    """(DDS bytes of `role`, licence bytes) from the pack in `folder`.

    Raises KeyError when the pack has no such role.
    """
    manifest = json.loads((folder / MANIFEST).read_text(encoding="utf-8"))
    files = {t["role"]: t["file"] for t in manifest["textures"]}
    if role not in files:
        raise KeyError(f"pack {folder.name} has no texture role {role!r}")
    licence = (folder / manifest.get("licenceFile", "LICENSE.txt")).read_bytes()
    return (folder / files[role]).read_bytes(), licence
