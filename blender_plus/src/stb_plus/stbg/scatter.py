"""The scatter as handoff instance sets: shape meshes, placements files and grass maps.

`scatter.handoff_parts` owns where the instances stand; this module owns what draws them.
Each shape variant of a kind becomes one species (`<kind>_v<n>` when a kind has several
variants), a GLB of the shape at scale 1, a material from the pack's look and one
placements file of the instances that use that variant (STBG-6 follow-up).
"""

from __future__ import annotations

from dataclasses import dataclass, field, replace
from typing import Any

import numpy as np

from stb_plus.core import Material, Texture
from stb_plus.scatter import (
    FAR_SUFFIX,
    BiomeLook,
    InstanceSet,
    MapGrid,
    PlacementLayer,
    ScatterBuild,
    ScatterLook,
    Shape,
    build_grass_maps,
    group_name,
    handoff_parts,
    look_of,
)
from stb_plus.stbg.constants import (
    MESH_DIR,
    SCATTER_ROLES,
    SCATTER_SPECULAR,
    SCATTER_TEXTURE_KIND,
    VEGETATION_ROLE,
)
from stb_plus.stbg.glb import MeshArrays, glb_bytes
from stb_plus.stbg.materials import MaterialTable
from stb_plus.stbg.names import safe_name, unique


@dataclass(frozen=True)
class ScatterParts:
    """What the scatter adds to a handoff."""

    meshes: list[dict[str, Any]] = field(default_factory=list)
    files: dict[str, bytes] = field(default_factory=dict)
    instances: list[dict[str, Any]] = field(default_factory=list)
    vegetation: dict[str, Any] | None = None
    biome: BiomeLook = field(default_factory=BiomeLook)


def scatter_groups(scatter: ScatterBuild | None) -> frozenset[str]:
    """Names of the kn5 groups holding the scatter's merged meshes (near and far), per rule.

    Empty for no scatter or one with no placed layer: then the kn5's scatter stays in the
    handoff as plain meshes, since nothing else carries it.
    """
    if scatter is None or scatter.layer is None:
        return frozenset()
    kinds = [rule.kind for rule in scatter.pack.settings.rules]
    return frozenset(group_name(kind + suffix) for kind in kinds for suffix in ("", FAR_SUFFIX))


def vertex_normals(shape: Shape) -> np.ndarray:
    """Unit normals (n, 3) of a shape: each vertex sums its triangles' area-weighted normals."""
    corners = shape.positions[shape.triangles]
    face = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    summed = np.zeros_like(shape.positions, dtype=np.float64)
    for corner in range(3):
        np.add.at(summed, shape.triangles[:, corner], face)
    length = np.linalg.norm(summed, axis=1, keepdims=True)
    return np.asarray(np.where(length > 0, summed / np.maximum(length, 1e-12), [0.0, 1.0, 0.0]))


def shape_arrays(shape: Shape) -> MeshArrays:
    """A shape as GLB arrays; normals worked out from the triangles when it has none."""
    normals = shape.normals if shape.normals is not None else vertex_normals(shape)
    return MeshArrays(shape.positions, normals, shape.uvs, np.asarray(shape.triangles).ravel())


def look_material(look: ScatterLook) -> Material:
    """A material standing for a pack look: diffuse and normal maps, matte, alpha-tested if asked.

    The kn5 scatter material (`build.kn5_scatter`) draws the same look with the same matte
    specular; only the numbers the manifest keeps are repeated here.
    """
    samplers = {"txDiffuse": f"{look.texture}.dds"}
    if look.normal is not None:
        samplers["txNormal"] = f"{look.normal}.dds"
    properties = {"ksSpecular": SCATTER_SPECULAR}
    if look.alpha_ref is not None:
        properties["ksAlphaRef"] = look.alpha_ref
    name = f"scatter_{look.texture}"
    return Material(name, look.shader, 0, look.alpha_ref is not None, 0, properties, samplers)


def _variant_set(instances: InstanceSet, variant: int, name: str) -> InstanceSet:
    """The instances of `instances` that use shape variant `variant`, as species `name`."""
    placement = instances.placement
    keep = placement.variant == variant
    return InstanceSet(
        replace(
            placement,
            rule=replace(placement.rule, kind=name),
            positions=placement.positions[keep],
            yaw=placement.yaw[keep],
            scale=placement.scale[keep],
            variant=placement.variant[keep],
            chunk=placement.chunk[keep],
        )
    )


def _material(scatter: ScatterBuild, role: str, table: MaterialTable) -> tuple[str, str]:
    """The glTF material name and manifest id for the pack texture role's look."""
    look = look_of(scatter.pack.looks, role)
    material = look_material(look)
    textures = {
        name: Texture(SCATTER_TEXTURE_KIND, name, scatter.pack.style.textures[r].data)
        for name, r in zip(material.samplers.values(), (look.texture, look.normal), strict=False)
        if r is not None
    }
    return material.name, table.resolve(material, textures)


def _mesh_entry(
    mesh_id: str, arrays: MeshArrays, first: np.ndarray, kind: tuple[str, dict[str, str]]
) -> dict[str, Any]:
    """The handoff entry of a species mesh placed at `first`; `kind` is its role and materials."""
    low, high = arrays.positions.min(axis=0), arrays.positions.max(axis=0)
    return {
        "id": mesh_id,
        "file": f"{MESH_DIR}/{mesh_id}.glb",
        "position": [float(v) for v in first],
        "bounds_min": [float(v) for v in low],
        "bounds_max": [float(v) for v in high],
        "role": kind[0],
        "render": True,
        "collision": False,
        "surface": None,
        "materials": kind[1],
        "lod_group": None,
        "lod": 0,
    }


def scatter_parts(
    scatter: ScatterBuild,
    materials: MaterialTable,
    taken: set[str],
    grid: MapGrid | None = None,
) -> ScatterParts:
    """The scatter's meshes, instance sets, placements files, grass maps and GLB files.

    Its textures are added through `materials`; `taken` holds the mesh ids already used
    and gains the new ones. With a terrain `grid` the grass maps are drawn again on it, so
    they share the terrain's samples. A scatter with no placed layer gives nothing.
    """
    layer = scatter.layer
    if layer is None:
        return ScatterParts()
    # Step 1: one species per used shape variant, with its mesh and material.
    sets, lods, meshes, blobs = [], {}, [], {}
    for instances in layer.sets:
        rule = instances.placement.rule
        shapes = scatter.pack.shapes(rule)
        gltf, ident = _material(scatter, rule.texture, materials)
        for variant in sorted({int(v) for v in instances.placement.variant}):
            name = rule.kind if len(shapes) == 1 else f"{rule.kind}_v{variant}"
            mine = _variant_set(instances, variant, name)
            mesh_id = unique(safe_name(name), taken)
            taken.add(mesh_id)
            sets.append(mine)
            lods[name] = [mesh_id]
            arrays = shape_arrays(shapes[variant % len(shapes)])
            first = mine.placement.positions[0]
            role = SCATTER_ROLES.get(rule.shape, VEGETATION_ROLE)
            meshes.append(_mesh_entry(mesh_id, arrays, first, (role, {gltf: ident})))
            blobs[f"{MESH_DIR}/{mesh_id}.glb"] = glb_bytes(arrays, gltf)
    # Step 2: the placements files, entries and grass maps from the shared layer.
    grass = layer.grass
    if grid is not None and grass is not None:
        grass = build_grass_maps(scatter.pack.settings, scatter.site, scatter.density_scale, grid)
    parts = handoff_parts(PlacementLayer(tuple(sets), grass), lods)
    # Step 3: the pack's biome look rides on the grass entry, so a biome's tracks look alike.
    biome = scatter.pack.biome_look
    vegetation = parts.vegetation
    if vegetation is not None and biome.grass:
        vegetation = {**vegetation, "grass": {**vegetation["grass"], "look": biome.grass_entry()}}
    return ScatterParts(meshes, {**parts.files, **blobs}, parts.instances, vegetation, biome)
