"""What a preview draws of an AC package: the meshes AC shows and their textured look.

The visual check (`stb_plus.blender.snapshot`) draws flat colours from the .blend's
tags. A preview instead shows what AC loads: every kn5 mesh that is visible and
renderable at the nearest level of detail, with its own textures. AC's shaders are
approximated by the few rules below, enough to judge layout, colours and textures
(T-75); lighting, normal maps and specular are left to the renderer or left out.

- `ksPerPixelMultiMap_NMDetail`: diffuse times the detail, tiled `detailUVMultiplier`
  times (when `useDetail` is set).
- `ksMultilayer_fresnel_nm`: diffuse times the four details weighted by the mask's
  RGBA, each tiled by `multR` to `multA`.
- every other shader: the diffuse alone. Alpha-tested materials cut out at their
  `ksAlphaRef`; alpha-blended ones (blend mode 1) blend.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.build import to_blender
from stb_plus.core import Kn5, Material

PLAIN, DETAIL, MULTILAYER = "plain", "detail", "multilayer"
"""How a material's textures combine (see the module notes)."""
OPAQUE, CLIP, BLEND = "opaque", "clip", "blend"
"""How a material's alpha is used."""
DETAIL_SHADER = "ksPerPixelMultiMap_NMDetail"
"""The road and run-off shader: diffuse times a tiled detail."""
MULTILAYER_SHADER = "ksMultilayer_fresnel_nm"
"""The ground shader: diffuse times four details weighted by a mask."""
LAYERS = (
    ("txDetailR", "multR"),
    ("txDetailG", "multG"),
    ("txDetailB", "multB"),
    ("txDetailA", "multA"),
)
"""Multilayer detail samplers in mask channel order, each with its tiling property."""
BLEND_MODE_ALPHA = 1
"""A kn5 material's blend mode for alpha blending."""
DEFAULT_ALPHA_REF = 0.5
"""Cut-out threshold when an alpha-tested material has no `ksAlphaRef`."""
DATA_SAMPLERS = frozenset({"txMask", "txNormal", "txNormalDetail", "txMaps", "txMapsDetail"})
"""Samplers holding data (weights, normals, maps), not colour: loaded as Non-Color."""
POSITION, UV = slice(0, 3), slice(6, 8)
"""Columns of a kn5 vertex: position and texture coordinates."""


@dataclass(frozen=True)
class PreviewMaterial:
    """A kn5 material as the preview draws it.

    Attributes:
        name: the kn5 material's name.
        kind: `PLAIN`, `DETAIL` or `MULTILAYER`.
        diffuse: the diffuse texture's name (None draws mid grey).
        layers: detail textures with their UV tiling, in the order they multiply in
            (one for `DETAIL`, the mask's R, G, B, A for `MULTILAYER`).
        mask: the multilayer mask's texture name.
        alpha: `OPAQUE`, `CLIP` or `BLEND`.
        alpha_ref: the cut-out threshold for `CLIP`.

    """

    name: str
    kind: str
    diffuse: str | None
    layers: tuple[tuple[str, float], ...] = ()
    mask: str | None = None
    alpha: str = OPAQUE
    alpha_ref: float = DEFAULT_ALPHA_REF


@dataclass(frozen=True)
class PreviewMesh:
    """One drawn kn5 mesh in Blender's frame (Z up), world positions."""

    name: str
    positions: np.ndarray = field(repr=False)
    uvs: np.ndarray = field(repr=False)
    faces: np.ndarray = field(repr=False)
    material: int


def is_colour_sampler(sampler: str) -> bool:
    """True when `sampler` holds colour (sRGB); False for mask, normal and data textures."""
    return sampler not in DATA_SAMPLERS


def preview_material(material: Material) -> PreviewMaterial:
    """How the preview draws `material` (see the module notes)."""
    # Step 1: how its alpha is used.
    samplers, props = material.samplers, material.properties
    alpha = BLEND if material.blend_mode == BLEND_MODE_ALPHA else OPAQUE
    if material.alpha_tested:
        alpha = CLIP
    # why: an explicit ksAlphaRef of 0 means "keep everything", so only a missing one defaults.
    ref = props.get("ksAlphaRef", DEFAULT_ALPHA_REF)
    base = PreviewMaterial(
        material.name, PLAIN, samplers.get("txDiffuse"), alpha=alpha, alpha_ref=ref
    )
    # Step 2: the two-scale shaders, when their textures are there.
    if material.shader == DETAIL_SHADER and "txDetail" in samplers and props.get("useDetail", 1):
        layer = (samplers["txDetail"], props.get("detailUVMultiplier", 1.0))
        return PreviewMaterial(**{**base.__dict__, "kind": DETAIL, "layers": (layer,)})
    if material.shader == MULTILAYER_SHADER and "txMask" in samplers:
        layers = tuple((samplers[s], props.get(m, 1.0)) for s, m in LAYERS if s in samplers)
        if len(layers) == len(LAYERS):
            return PreviewMaterial(
                **{
                    **base.__dict__,
                    "kind": MULTILAYER,
                    "layers": layers,
                    "mask": samplers["txMask"],
                }
            )
    return base


def preview_meshes(
    kn5: Kn5, offset: tuple[float, float, float] = (0.0, 0.0, 0.0)
) -> list[PreviewMesh]:
    """Every mesh of `kn5` AC draws up close, in world space, Blender's frame.

    A mesh is drawn when its node is active, it is visible and renderable, and it is
    in the nearest level of detail (`lod_in` 0). `offset` is the model's position
    from `models.ini` (kn5 frame), added to every vertex.
    """
    meshes = []
    for node, world in kn5.root.walk():
        mesh = node.mesh
        # Step 1: only what AC draws at the nearest level of detail.
        if (
            mesh is None
            or not (node.active and mesh.visible and mesh.renderable)
            or mesh.lod_in > 0
        ):
            continue
        # Step 2: local positions through the node's world matrix (row vectors).
        local = mesh.vertices[:, POSITION]
        placed = np.hstack([local, np.ones((len(local), 1))]) @ world
        positions = to_blender(placed[:, :3] + np.asarray(offset))
        faces = mesh.indices.reshape(-1, 3).astype(np.int64)
        # why: kn5 v runs down the image; Blender's preview stores the decoded rows top
        # row first from the bottom, which flips v back, so UVs stay as they are.
        uvs = mesh.vertices[:, UV].astype(np.float64)
        meshes.append(PreviewMesh(node.name, positions, uvs, faces, mesh.material_id))
    return meshes
