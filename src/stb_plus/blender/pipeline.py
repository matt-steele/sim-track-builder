"""The headless build: document plus AC package in, `.blend` and a JSON report out.

Run inside Blender (see `scripts/blender/build.sh`). Steps: check the document's
version, prepare the plan (outside-Blender logic), create the scene, apply Tier 1
materials, bake AO, save, then reopen the saved file and check that every physics
mesh came through unchanged. Last, the polished AC package is written beside the
`.blend` (in a folder named after the track) and checked. Like the `.blend`, that
folder is replaced on every run, so the build can run again into the same place.
"""

from __future__ import annotations

import json
import time
from dataclasses import asdict, dataclass
from pathlib import Path
from typing import Any

import bpy
import numpy as np

from stb_plus.blender import materials
from stb_plus.blender.bake import AO_ATTRIBUTE, bake_ao
from stb_plus.blender.objects import collection, mesh_object, mesh_vertices
from stb_plus.build import (
    BuildPlan,
    export_package,
    passthrough_problems,
    prepare,
    remove_earlier_export,
)
from stb_plus.core import load_package, open_source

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


def run(options: BuildOptions) -> dict[str, Any]:
    """Builds the `.blend` and returns the report (also written beside it as JSON)."""
    started = time.monotonic()
    # Step 1: inputs and the plan.
    document = json.loads(options.document.read_text(encoding="utf-8"))
    _check_version(document)
    source = open_source(options.package)
    package = load_package(source)
    plan = prepare(document, package)
    # Step 2: a clean scene, filled from the plan, baked and saved.
    bpy.ops.wm.read_factory_settings(use_empty=True)
    road, physics = _populate(plan)
    if options.bake:
        bake_ao(road, [o for o in physics if o.get("stb_surface") in HIDDEN_IN_BAKE])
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
        "trackId": document["meta"]["trackId"],
        "roadChunks": len(plan.road),
        "physicsMeshes": len(plan.physics),
        "visualMeshes": len(plan.visual),
        "conform": asdict(plan.conform) | {"passed": plan.conform.passed},
        "export": export.as_dict(),
        "problems": problems,
        "passed": plan.conform.passed and not problems and export.passed,
        "seconds": round(time.monotonic() - started, 1),
    }
    report_path = options.output.with_suffix(".report.json")
    report_path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report


def _check_version(document: dict[str, Any]) -> None:
    """Raises ValueError unless the document is stb-intermediate with a supported major."""
    schema = document.get("schema", {})
    major = int(str(schema.get("version", "-1")).split(".", 1)[0])
    if schema.get("name") != "stb-intermediate" or major != SUPPORTED_MAJOR:
        raise ValueError(
            f"unsupported document {schema!r}; this build reads major {SUPPORTED_MAJOR}"
        )


def _populate(plan: BuildPlan) -> tuple[list[bpy.types.Object], list[bpy.types.Object]]:
    """Creates the road, physics and visual objects; returns (road, physics)."""
    asphalt = materials.asphalt()
    road_collection = collection(COLLECTIONS["road"])
    road = []
    for data in plan.road:
        obj = mesh_object(data, road_collection)
        obj.data.materials.append(asphalt)
        road.append(obj)
    physics_collection = collection(COLLECTIONS["physics"])
    physics = []
    for data in plan.physics:
        obj = mesh_object(data, physics_collection)
        obj.data.materials.append(materials.surface_material(data.tags["stb_surface"]))
        physics.append(obj)
    visual_collection = collection(COLLECTIONS["visual"])
    for data in plan.visual:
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
    # Road: every chunk present, with baked AO when a bake was asked for.
    for data in plan.road:
        obj = objects.get(data.name)
        if obj is None:
            problems.append(f"road chunk {data.name} missing")
        elif baked and AO_ATTRIBUTE not in obj.data.color_attributes:
            problems.append(f"road chunk {data.name} has no baked AO")
    return problems


def _same_vertices(saved: np.ndarray, planned: np.ndarray) -> bool:
    """Whether saved vertices equal the planned ones rounded to float32, exactly."""
    return bool(np.array_equal(saved, np.asarray(planned, dtype=np.float32)))
