"""The Blender build writes its package from the saved .blend's Game collection, and that
package is byte-identical to the plan export given what only the scene makes.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`). Every fixture with
a document is built twice, without the AO bake and with it, and compared with the
in-memory plan export given the kerbs the kerb node group built (and, when baked, the
AO and the baked slots and normal maps) read back from the saved `.blend`.
"""

from __future__ import annotations

import json
from dataclasses import replace
from pathlib import Path
from typing import Any

import bpy
import numpy as np
import pytest

from stb_plus.bake import with_normals
from stb_plus.blender import BuildOptions, run
from stb_plus.blender.bake import AO_IMAGE, image_grey
from stb_plus.blender.bake_normals import NORMAL_IMAGE
from stb_plus.blender.bake_slots import filled_bytes, kept_slots
from stb_plus.blender.bake_stage import HIGH_TAG, MATERIAL_TAG
from stb_plus.blender.bake_terrain import TERRAIN_SCOPE
from stb_plus.blender.game import GAME
from stb_plus.blender.game_read import game_models
from stb_plus.blender.kerbs import read_kerbs
from stb_plus.blender.materials import ROAD_SHADER
from stb_plus.build import (
    BuildChoices,
    BuildPlan,
    compose_package,
    physics_meshes,
    planned,
    road_look,
    terrain_sources,
    with_kerbs,
    write_package,
)
from stb_plus.core import load_package, open_source, write_kn5
from stb_plus.terrain import TERRAIN_SHADER, baked_textures

FIXTURES = Path(__file__).resolve().parents[2] / "contract/fixtures"
DOCUMENTS = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))


def _files(folder: Path) -> dict[str, bytes]:
    return {
        p.relative_to(folder).as_posix(): p.read_bytes() for p in folder.rglob("*") if p.is_file()
    }


def _built(document: Path, blend: Path, bake: bool) -> dict[str, Any]:
    """The Blender build's report; its kn5 files come from the reopened .blend's Game."""
    package = next(document.parent.glob("*_ac.zip"))
    report = run(BuildOptions(document, package, blend, bake=bake))
    assert report["kn5From"] == GAME
    assert report["passed"], report["problems"] + report["export"]["problems"]
    assert report["aoAtlas"]["baked"] is bake
    return report


def _same_package(scene_folder: Path, plan_folder: Path, blend: Path) -> None:
    """Both folders hold the same files byte for byte, and the .blend's Game writes them."""
    scene, plan = _files(scene_folder), _files(plan_folder)
    assert sorted(scene) == sorted(plan)
    assert [name for name in scene if scene[name] != plan[name]] == []
    # Every kn5 of the package is in the .blend's Game collection, and nothing else is.
    kns = sorted(name for name in scene if name.endswith(".kn5"))
    # The saved .blend still holds what was written: Game reads back to the same kn5.
    bpy.ops.wm.open_mainfile(filepath=str(blend))
    models = game_models()
    assert sorted(file for file, _ in models) == kns
    for file, kn5 in models:
        assert write_kn5(kn5) == scene[file]


@pytest.mark.parametrize("document", DOCUMENTS, ids=lambda p: p.parent.name)
def test_the_scene_package_is_byte_identical_to_the_plan_package(
    document: Path, tmp_path: Path
) -> None:
    blend = tmp_path / "scene" / "track.blend"
    report = _built(document, blend, bake=False)
    # The plan path, with the same terrain sources the build used and the scene's kerbs.
    bpy.ops.wm.open_mainfile(filepath=str(blend))
    package_path = next(document.parent.glob("*_ac.zip"))
    data = json.loads(document.read_text(encoding="utf-8"))
    source = open_source(package_path)
    package = load_package(source)
    plan = _scene_kerbs(
        planned(data, package, BuildChoices(), terrain_sources(data, document.parent, None)),
        package,
    )
    plan = replace(plan, look=road_look(plan, source))
    assert write_package(compose_package(plan, package, source), tmp_path / "plan").passed
    track = report["trackId"]
    _same_package(blend.parent / track, tmp_path / "plan" / track, blend)


@pytest.mark.parametrize("document", DOCUMENTS, ids=lambda p: p.parent.name)
def test_the_baked_scene_package_is_byte_identical_to_the_plan_package(
    document: Path, tmp_path: Path
) -> None:
    blend = tmp_path / "scene" / "track.blend"
    report = _built(document, blend, bake=True)
    # The AO as the saved .blend holds it: the scene, not the bake's memory, is the truth.
    bpy.ops.wm.open_mainfile(filepath=str(blend))
    ao = image_grey(bpy.data.images[AO_IMAGE])
    assert int(ao.min()) == report["aoAtlas"]["min"] < 255
    # The in-memory plan export, with the build's road look and that AO.
    package_path = next(document.parent.glob("*_ac.zip"))
    data = json.loads(document.read_text(encoding="utf-8"))
    source = open_source(package_path)
    package = load_package(source)
    sources = terrain_sources(data, document.parent, None)
    plan = _scene_kerbs(planned(data, package, BuildChoices(), sources), package)
    # The road's textures are its material's graph baked to slots, as the .blend holds them.
    baked = kept_slots(ROAD_SHADER)
    assert report["bake"]["road"] == {"shader": ROAD_SHADER, "side": baked["txDiffuse"].shape[0]}
    assert report["sun"]["source"] in ("sky", "sky time, meta.geo place", "default")
    plan = replace(plan, look=replace(road_look(plan, source), ao=ao, baked=baked))
    # So are the terrain's mask and macro, with the lost relief's shade in the macro.
    if plan.terrain is not None:
        part = plan.terrain
        slots = kept_slots(TERRAIN_SHADER, TERRAIN_SCOPE)
        assert report["bake"]["terrain"]["side"] == slots["txMask"].shape[0]
        assert report["bake"]["terrain"]["reliefPx"] in (None, part.relief_px)
        paint = replace(part.paint, textures=baked_textures(part.paint.textures, slots))
        plan = replace(plan, terrain=replace(part, paint=paint))
    # The edges' relief tiles' normal maps, as the .blend holds them, in their materials.
    maps = _baked_normals()
    assert report["bake"]["normalsInKn5"] == sorted(maps)
    composed = compose_package(plan, package, source)
    models = [(model.file, with_normals(model.kn5, maps)[0]) for model in composed.models]
    assert write_package(composed.with_models(models), tmp_path / "plan").passed
    track = report["trackId"]
    _same_package(blend.parent / track, tmp_path / "plan" / track, blend)


def _scene_kerbs(plan: BuildPlan, package: Any) -> BuildPlan:
    """`plan` with the kerbs the open file's kerb objects build, as the build takes them."""
    assert plan.edges is not None
    return replace(plan, edges=with_kerbs(plan.edges, read_kerbs(), physics_meshes(package)))


def _baked_normals() -> dict[str, np.ndarray]:
    """Every tagged low object's baked normal map in the open file, by kn5 material."""
    return {
        str(obj[MATERIAL_TAG]): filled_bytes(bpy.data.images[NORMAL_IMAGE.format(obj.name)])
        for obj in bpy.data.objects
        if HIGH_TAG in obj
    }
