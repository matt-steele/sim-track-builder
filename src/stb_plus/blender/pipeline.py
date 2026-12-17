"""The headless build: document plus AC package in, `.blend` and a JSON report out.

Run inside Blender (see `scripts/blender/build.sh`). Steps: check the document's
version, prepare the plan (outside-Blender logic), create the scene (road, physics,
visual meshes, kerbs and barriers, run-off), apply Tier 1 materials (the road with its wear
maps), bake AO into the road atlas, save, then reopen the saved file and check that
every physics mesh came through unchanged and every road chunk and edge mesh is there.
The baked atlas becomes the road's AO texture in the kn5. Last, the polished AC
package is written beside the `.blend` (in a folder named after the track) and
checked. Like the `.blend`, that folder is replaced on every run, so the build can run
again into the same place.
"""

from __future__ import annotations

import json
import time
from dataclasses import asdict, dataclass, replace
from pathlib import Path
from typing import Any

import bpy
import numpy as np

from stb_plus.blender import edges, materials, props, runoff, scatter, terrain
from stb_plus.blender.bake import AO_IMAGE, ATLAS_UV, add_uv_layer, ao_image, bake_ao
from stb_plus.blender.objects import collection, mesh_object, mesh_vertices
from stb_plus.build import (
    ATLAS_PX,
    BuildPlan,
    RoadAtlas,
    RoadLook,
    default_look,
    export_package,
    passthrough_problems,
    prepare,
    prepare_terrain,
    remove_earlier_export,
    road_atlas,
    shown_visuals,
    terrain_report,
    terrain_sources,
    with_terrain_scatter,
    worn_look,
)
from stb_plus.core import TrackPackage, load_package, open_source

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


def run(options: BuildOptions) -> dict[str, Any]:
    """Builds the `.blend` and returns the report (also written beside it as JSON)."""
    started = time.monotonic()
    # Step 1: inputs and the plan.
    document = json.loads(options.document.read_text(encoding="utf-8"))
    _check_version(document)
    source = open_source(options.package)
    package = load_package(source)
    plan = prepare(document, package)
    look = worn_look(default_look(), plan.grid, source, plan.markings)
    plan = _with_terrain(plan, package, document, options)
    atlas = road_atlas(plan.grid, look.pack.textures["detail"].tile_m)
    # Step 2: a clean scene, filled from the plan, baked into the atlas and saved.
    bpy.ops.wm.read_factory_settings(use_empty=True)
    road, physics = _populate(plan, atlas, look)
    _dress(plan, package)
    if options.bake:
        hidden = [o for o in physics if o.get("stb_surface") in HIDDEN_IN_BAKE]
        look = replace(look, ao=bake_ao(road, hidden))
    plan = replace(plan, look=look)
    options.output.parent.mkdir(parents=True, exist_ok=True)
    bpy.ops.wm.save_as_mainfile(filepath=str(options.output))
    # Step 3: reopen what was saved and check the physics meshes and the road.
    problems = verify(options.output, plan, baked=options.bake)
    # Step 4: the polished AC package, written from the plan and read back to check.
    # why: an earlier run's folder would make export_package refuse (exit 2 on a rerun);
    # the input package is never removed, even when it sits where the output goes.
    remove_earlier_export(options.output.parent, package.track_id, options.package)
    export = export_package(plan, package, source, options.output.parent)
    report = {
        "output": options.output.name,
        "aoAtlas": _atlas_report(atlas, look),
        "trackId": document["meta"]["trackId"],
        "roadChunks": len(plan.road),
        "physicsMeshes": len(plan.physics),
        "visualMeshes": len(shown_visuals(plan)),
        **_dressing_meshes(plan),
        "conform": asdict(plan.conform) | {"passed": plan.conform.passed},
        "export": export.as_dict(),
        "terrain": terrain_report(plan.terrain, export.problems),
        "problems": problems,
        "passed": plan.conform.passed and not problems and export.passed,
        "seconds": round(time.monotonic() - started, 1),
    }
    report_path = options.output.with_suffix(".report.json")
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report


def _with_terrain(
    plan: BuildPlan, package: TrackPackage, document: dict[str, Any], options: BuildOptions
) -> BuildPlan:
    """`plan` with the terrain round `package` (document heights, artefact) and scatter on it."""
    sources = terrain_sources(document, options.document.parent, options.terrain)
    return with_terrain_scatter(replace(plan, terrain=prepare_terrain(package, sources)), package)


def _dressing_meshes(plan: BuildPlan) -> dict[str, int]:
    """Meshes per Tier 2 dressing stage in the plan, for the build report (0 when absent)."""
    return {
        "edgeMeshes": len(plan.edges.meshes) if plan.edges else 0,
        "scatterMeshes": len(plan.scatter.meshes) if plan.scatter else 0,
        "propsMeshes": len(plan.props.meshes) if plan.props else 0,
        "runoffMeshes": len(plan.runoff.meshes) if plan.runoff else 0,
    }


def _dress(plan: BuildPlan, package: TrackPackage) -> None:
    """Adds the plan's Tier 2 dressing: kerbs, barriers, terrain, run-off, scatter, props."""
    edges.add_edges(plan)
    terrain.add_terrain(plan, package)
    runoff.add_runoff(plan)
    scatter.add_scatter(plan)
    props.add_props(plan)


def _atlas_report(atlas: RoadAtlas, look: RoadLook) -> dict[str, Any]:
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


def _check_version(document: dict[str, Any]) -> None:
    """Raises ValueError unless the document is stb-intermediate with a supported major."""
    schema = document.get("schema", {})
    major = int(str(schema.get("version", "-1")).split(".", 1)[0])
    if schema.get("name") != "stb-intermediate" or major != SUPPORTED_MAJOR:
        raise ValueError(
            f"unsupported document {schema!r}; this build reads major {SUPPORTED_MAJOR}"
        )


def _populate(
    plan: BuildPlan, atlas: RoadAtlas, look: RoadLook
) -> tuple[list[bpy.types.Object], list[bpy.types.Object]]:
    """Creates the road, physics and visual objects; returns (road, physics).

    Each road chunk gets its atlas UVs as a second UV layer, for the AO bake and the
    wear maps; the road material draws `look` as the kn5 will.
    """
    asphalt = materials.asphalt(ao_image(ATLAS_PX), look, atlas.detail_multiplier)
    road_collection = collection(COLLECTIONS["road"])
    road = []
    for data, uvs in zip(plan.road, atlas.uvs, strict=True):
        obj = mesh_object(data, road_collection)
        add_uv_layer(obj, ATLAS_UV, uvs, data.faces)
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
    problems += edges.missing(plan)
    for name in materials.WEAR_IMAGES.values():
        wear = bpy.data.images.get(name)
        if wear is None or wear.packed_file is None:
            problems.append(f"wear image {name} is not in the saved file")
    problems += terrain.missing(plan) + runoff.missing(plan)
    problems += scatter.missing(plan)
    problems += props.missing(plan)
    image = bpy.data.images.get(AO_IMAGE)
    if baked and (image is None or image.packed_file is None):
        problems.append(f"baked AO image {AO_IMAGE} is not in the saved file")
    return problems


def _same_vertices(saved: np.ndarray, planned: np.ndarray) -> bool:
    """Whether saved vertices equal the planned ones rounded to float32, exactly."""
    return bool(np.array_equal(saved, np.asarray(planned, dtype=np.float32)))
