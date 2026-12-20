"""Textured preview renders of an AC package, as AC loads it (T-75).

Reads the package's kn5 models, draws every mesh AC shows up close with its own
textures (`stb_plus.visual.kn5_preview` says which meshes and how their textures
combine), lights the scene with the document's sun (`bake.document_sun`, the lamp the
build puts in the `.blend`) and a plain sky, and renders the document's
aerial and chase views with EEVEE. For looking at a build, not for the visual check:
the pictures depend on lighting and sampling (`stb_plus.blender.snapshot` makes the
deterministic ones).
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import bpy
import numpy as np

from stb_plus.bake import document_sun
from stb_plus.blender.bake_scene import add_sun
from stb_plus.blender.objects import collection, mesh_object
from stb_plus.blender.snapshot import make_camera, point_camera
from stb_plus.build import MeshData
from stb_plus.core import Kn5, decode_dds, load_package, open_source
from stb_plus.visual import (
    BLEND,
    CLIP,
    DETAIL,
    MULTILAYER,
    PreviewMaterial,
    is_colour_sampler,
    preview_material,
    preview_meshes,
    views_for,
)

COLLECTION = "stb_preview"
"""Collection that holds the preview's meshes."""
PREVIEW_FRACTIONS = (0.02, 0.15, 0.35, 0.55, 0.8)
"""Where along the lap the chase views stand (shares of the lap length)."""
SKY = (0.55, 0.68, 0.85)
"""Plain sky colour, which also lights the scene softly."""
SKY_STRENGTH = 0.8
"""Sky light strength."""
GREY = (0.5, 0.5, 0.5, 1.0)
"""Base colour of a material without a diffuse texture."""
ROUGHNESS = 0.9
"""Principled roughness: AC1's natural surfaces are matte (specular near 0)."""
CHANNELS = 4
"""RGBA channels in a Blender image."""


@dataclass(frozen=True)
class PreviewOptions:
    """Where to read and write: the package, the document for cameras, the output folder.

    `size` is the picture's (width, height) in pixels; `samples` EEVEE's samples.
    """

    package: Path
    document: Path
    out_dir: Path
    size: tuple[int, int] = (1280, 720)
    samples: int = 16


def preview(options: PreviewOptions) -> list[Path]:
    """Builds the package's scene and renders every view; returns the pictures written."""
    # Step 1: the package's drawn meshes with their materials.
    package = load_package(open_source(options.package))
    target = collection(COLLECTION)
    for model in package.models:
        add_model(model.kn5, model.position, target)
    # Step 2: light, look and cameras from the document; its sun is the build's.
    scene = bpy.context.scene
    _look(scene, options)
    document = json.loads(options.document.read_text(encoding="utf-8"))
    add_sun(document_sun(document)).hide_render = False
    camera = make_camera(scene)
    options.out_dir.mkdir(parents=True, exist_ok=True)
    written = []
    for view in views_for(document, PREVIEW_FRACTIONS):
        point_camera(camera, view)
        scene.render.filepath = str(options.out_dir / f"{view.name}.png")
        bpy.ops.render.render(write_still=True)
        written.append(Path(scene.render.filepath))
    return written


def add_model(kn5: Kn5, position: tuple[float, float, float], target: Any) -> int:
    """Adds every mesh of `kn5` AC draws up close, textured; returns how many."""
    images: dict[Any, Any] = {}
    data = {t.name: t.data for t in kn5.textures}
    materials = [material_for(preview_material(m), data, images) for m in kn5.materials]
    meshes = preview_meshes(kn5, position)
    for mesh in meshes:
        obj = mesh_object(
            MeshData(mesh.name, mesh.positions, mesh.faces, mesh.uvs), target, clean=True
        )
        obj.data.materials.append(materials[mesh.material])
    return len(meshes)


def image_for(
    name: str, data: dict[str, bytes], images: dict[Any, Any], colour: bool = True
) -> Any:
    """The decoded texture `name` as a packed image (cached in `images` by name and colour); None if absent.

    Rows go in top row first, so the image's first row sits at v = 0, the kn5's own
    orientation, and the kn5's UVs need no flip. `colour` False loads it as Non-Color
    data (masks, normals), so Blender does not apply the sRGB curve to it.
    """
    # why: the cache is keyed by colour too, so one texture used as colour and as data
    # gets two images, each with its own colour space.
    key = (name, colour)
    if key in images or name not in data:
        return images.get(key)
    top = decode_dds(data[name])[0]
    rows, cols = top.shape[:2]
    image = bpy.data.images.new(f"stb_preview_{name}", cols, rows, alpha=True)
    image.colorspace_settings.name = "sRGB" if colour else "Non-Color"
    image.pixels.foreach_set((top.astype(np.float32) / 255.0).ravel())
    image.pack()
    images[key] = image
    return image


def material_for(look: PreviewMaterial, data: dict[str, bytes], images: dict[Any, Any]) -> Any:
    """A Blender material drawing `look`: diffuse, times its details, with its alpha."""
    # Step 1: the base colour, grey without a diffuse texture.
    material = bpy.data.materials.new(f"stb_preview_{look.name}")
    material.use_nodes = True
    tree = material.node_tree
    shader = tree.nodes["Principled BSDF"]
    shader.inputs["Roughness"].default_value = ROUGHNESS
    diffuse = _texture(tree, image_for(look.diffuse or "", data, images), 1.0)
    if diffuse is None:
        shader.inputs["Base Color"].default_value = GREY
        return material
    colour = diffuse.outputs["Color"]
    # Step 2: the two-scale shaders multiply their details in.
    if look.kind in (DETAIL, MULTILAYER):
        colour = _details(tree, look, colour, (data, images))
    tree.links.new(colour, shader.inputs["Base Color"])
    # Step 3: cut-outs and blended decals use the diffuse alpha.
    if look.alpha in (CLIP, BLEND):
        _alpha(material, look, diffuse.outputs["Alpha"], shader)
    return material


def _details(tree: Any, look: PreviewMaterial, colour: Any, sources: tuple[dict, dict]) -> Any:
    """`colour` times the detail (DETAIL) or the mask-weighted four details (MULTILAYER)."""
    data, images = sources
    layers = [_texture(tree, image_for(name, data, images), scale) for name, scale in look.layers]
    if any(layer is None for layer in layers):
        return colour
    detail = layers[0].outputs["Color"]
    if look.kind == MULTILAYER:
        # Step 1: the mask's R, G, B and A weight the four details, summed.
        mask = _texture(
            tree, image_for(look.mask or "", data, images, colour=is_colour_sampler("txMask")), 1.0
        )
        if mask is None:
            return colour
        split = tree.nodes.new("ShaderNodeSeparateColor")
        tree.links.new(mask.outputs["Color"], split.inputs["Color"])
        weights = [
            split.outputs["Red"],
            split.outputs["Green"],
            split.outputs["Blue"],
            mask.outputs["Alpha"],
        ]
        terms = [
            _vector(tree, "SCALE", layer.outputs["Color"], weight)
            for layer, weight in zip(layers, weights, strict=True)
        ]
        detail = terms[0]
        for term in terms[1:]:
            detail = _vector(tree, "ADD", detail, term)
    # Step 2: the detail multiplies the diffuse, as AC's shader does.
    return _vector(tree, "MULTIPLY", colour, detail)


def _texture(tree: Any, image: Any, scale: float) -> Any:
    """An image node sampling the mesh's UVs times `scale`; None when `image` is None."""
    if image is None:
        return None
    node = tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    coords = tree.nodes.new("ShaderNodeTexCoord")
    mapping = tree.nodes.new("ShaderNodeMapping")
    mapping.inputs["Scale"].default_value = (scale, scale, 1.0)
    tree.links.new(coords.outputs["UV"], mapping.inputs["Vector"])
    tree.links.new(mapping.outputs["Vector"], node.inputs["Vector"])
    return node


def _vector(tree: Any, operation: str, a: Any, b: Any) -> Any:
    """A vector math node `operation` on sockets `a` and `b` (b is the scale for SCALE)."""
    node = tree.nodes.new("ShaderNodeVectorMath")
    node.operation = operation
    tree.links.new(a, node.inputs[0])
    # why: SCALE takes its factor on the float input (index 3), not the second vector.
    tree.links.new(b, node.inputs[3] if operation == "SCALE" else node.inputs[1])
    return node.outputs["Vector"]


def _alpha(material: Any, look: PreviewMaterial, alpha: Any, shader: Any) -> None:
    """Links the diffuse alpha: a hard cut at `alpha_ref` (CLIP) or blended (BLEND)."""
    if look.alpha == CLIP:
        cut = material.node_tree.nodes.new("ShaderNodeMath")
        cut.operation = "GREATER_THAN"
        cut.inputs[1].default_value = look.alpha_ref
        material.node_tree.links.new(alpha, cut.inputs[0])
        alpha = cut.outputs["Value"]
        material.surface_render_method = "DITHERED"
    else:
        material.surface_render_method = "BLENDED"
    material.node_tree.links.new(alpha, shader.inputs["Alpha"])


def _look(scene: Any, options: PreviewOptions) -> None:
    """EEVEE at the preview size and a plain sky, colours as stored (Standard)."""
    scene.render.engine = "BLENDER_EEVEE"
    scene.render.resolution_x, scene.render.resolution_y = options.size
    scene.render.resolution_percentage = 100
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGB"
    scene.eevee.taa_render_samples = options.samples
    scene.view_settings.view_transform = "Standard"
    if scene.world is None:
        scene.world = bpy.data.worlds.new("stb_preview_world")
    scene.world.use_nodes = True
    background = scene.world.node_tree.nodes["Background"]
    background.inputs["Color"].default_value = (*SKY, 1.0)
    background.inputs["Strength"].default_value = SKY_STRENGTH
