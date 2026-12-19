"""The Blender build's parts: its options, scene creation from the plan, and the check.

`steps.py` runs them as named steps (read, plan, road, each dressing stage, bake,
save, check, export); this module holds what those steps call. The check reopens the
saved file and makes sure every physics mesh came through unchanged and every road
chunk, edge mesh and packed image is there.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import bpy
import numpy as np

from stb_plus.blender import (
    decals,
    edges,
    materials,
    props,
    runoff,
    scatter,
    terrain,
    track_space,
)
from stb_plus.blender.bake import AO_IMAGE, ATLAS_UV, add_uv_layer, ao_image
from stb_plus.blender.objects import collection, mesh_object, mesh_vertices
from stb_plus.blender.road_layers import MASK_IMAGE
from stb_plus.build import (
    ATLAS_PX,
    TRACK_SPACE_UV,
    BuildChoices,
    BuildPlan,
    RoadAtlas,
    RoadLook,
    chunk_track_uvs,
    passthrough_problems,
    shown_visuals,
)
from stb_plus.surface import MASK_IMAGES

SUPPORTED_MAJOR = 0
"""Schema major version this build reads."""
COLLECTIONS = {"physics": "STB physics (passthrough)", "road": "STB road", "visual": "STB visual"}
"""Collection names by role."""
HIDDEN_IN_BAKE = ("ROAD", "KERB")
"""Physics surfaces that coincide with the visual road, left out of the AO bake."""


@dataclass(frozen=True)
class BuildOptions:
    """Inputs and outputs of one build."""

    document: Path
    package: Path
    output: Path
    bake: bool = True
    terrain: Path | None = None
    """Ingest artefact folder for the terrain's real heights and land cover."""
    choices: BuildChoices = field(default_factory=BuildChoices)
    """Region, preset and stages left out (`build.BuildChoices`)."""
    keep_ui: bool = False
    """Empty the open file instead of loading factory settings (the panel keeps its UI)."""
    from_blend: bool = False
    """Bake and export the open scene as edited, instead of building it again."""
    stbg: bool = False
    """Also write the `.stbg` handoff folder (`stb_plus.stbg`) beside the package."""


def dressing_meshes(plan: BuildPlan) -> dict[str, int]:
    """Meshes per Tier 2 dressing stage in the plan, for the build report (0 when absent)."""
    return {
        "edgeMeshes": len(plan.edges.meshes) if plan.edges else 0,
        "scatterMeshes": len(plan.scatter.meshes) if plan.scatter else 0,
        "propsMeshes": len(plan.props.meshes) if plan.props else 0,
        "decalMeshes": len(plan.decals.meshes) if plan.decals else 0,
        "runoffMeshes": len(plan.runoff.meshes) if plan.runoff else 0,
    }


def atlas_report(atlas: RoadAtlas, look: RoadLook) -> dict[str, Any]:
    """The AO atlas in the report: scale, wear size, and the darkest and mean AO if baked."""
    ao = look.ao
    report: dict[str, Any] = {
        "metresPerTexel": round(atlas.metres_per_texel, 4),
        "detailUVMultiplier": round(atlas.detail_multiplier, 3),
        "wearPx": look.wear.colour.shape[0] if look.wear is not None else 0,
        "baked": ao is not None,
    }
    if ao is not None:
        report |= {"min": int(ao.min()), "mean": round(float(ao.mean()), 1)}
    return report


def check_version(document: dict[str, Any]) -> None:
    """Raises ValueError unless the document is stb-intermediate with a supported major."""
    schema = document.get("schema", {})
    major = int(str(schema.get("version", "-1")).split(".", 1)[0])
    if schema.get("name") != "stb-intermediate" or major != SUPPORTED_MAJOR:
        raise ValueError(
            f"unsupported document {schema!r}; this build reads major {SUPPORTED_MAJOR}"
        )


def populate(
    plan: BuildPlan, atlas: RoadAtlas, look: RoadLook
) -> tuple[list[bpy.types.Object], list[bpy.types.Object]]:
    """Creates the road, physics and visual objects; returns (road, physics).

    Each road chunk gets its atlas UVs as a second UV layer, for the AO bake and the
    wear maps; the road material draws `look` as the kn5 will.
    """
    asphalt = materials.asphalt(ao_image(ATLAS_PX), look, atlas.detail_multiplier)
    road_collection = collection(COLLECTIONS["road"])
    road = []
    track_uvs = chunk_track_uvs(plan.grid)
    for index, (data, uvs) in enumerate(zip(plan.road, atlas.uvs, strict=True)):
        obj = mesh_object(data, road_collection)
        add_uv_layer(obj, ATLAS_UV, uvs, data.faces)
        add_uv_layer(obj, TRACK_SPACE_UV, track_uvs[index], data.faces)
        obj.data.materials.append(asphalt)
        road.append(obj)
    physics_collection = collection(COLLECTIONS["physics"])
    physics = []
    for data in plan.physics:
        obj = mesh_object(data, physics_collection)
        obj.data.materials.append(materials.surface_material(data.tags["stb_surface"]))
        physics.append(obj)
    visual_collection = collection(COLLECTIONS["visual"])
    for data in shown_visuals(plan):
        mesh_object(data, visual_collection).data.materials.append(
            materials.flat("stb_visual", materials.DEFAULT_COLOUR)
        )
    return road, physics


def verify(path: Path, plan: BuildPlan, baked: bool) -> list[str]:
    """Problems found by reopening the saved file: physics changed, road incomplete."""
    bpy.ops.wm.open_mainfile(filepath=str(path))
    objects = bpy.data.objects
    # Physics: same names and hashes as the source, and the same vertices.
    saved = {o.name: o["stb_sha256"] for o in objects if o.get("stb_role") == "physics"}
    problems = passthrough_problems(plan.manifest, saved)
    for data in plan.physics:
        obj = objects.get(data.name)
        if obj is not None and not _same_vertices(mesh_vertices(obj), data.vertices):
            problems.append(f"physics mesh {data.name} vertices moved")
    # Road: every chunk present with its atlas UVs, and the AO packed when baked.
    for data in plan.road:
        obj = objects.get(data.name)
        if obj is None:
            problems.append(f"road chunk {data.name} missing")
        elif ATLAS_UV not in obj.data.uv_layers:
            problems.append(f"road chunk {data.name} has no atlas UVs")
        elif TRACK_SPACE_UV not in obj.data.uv_layers:
            problems.append(f"road chunk {data.name} has no track-space UVs")
    problems += edges.missing(plan)
    for name in MASK_IMAGES:
        title = MASK_IMAGE.format(name)
        mask = bpy.data.images.get(title)
        if mask is None or mask.packed_file is None:
            problems.append(f"wear mask {title} is not in the saved file")
    problems += terrain.missing(plan) + runoff.missing(plan)
    problems += scatter.missing(plan)
    problems += props.missing(plan) + decals.missing(plan) + track_space.missing(plan)
    image = bpy.data.images.get(AO_IMAGE)
    if baked and (image is None or image.packed_file is None):
        problems.append(f"baked AO image {AO_IMAGE} is not in the saved file")
    return problems


def _same_vertices(saved: np.ndarray, planned: np.ndarray) -> bool:
    """Whether saved vertices equal the planned ones rounded to float32, exactly."""
    return bool(np.array_equal(saved, np.asarray(planned, dtype=np.float32)))
