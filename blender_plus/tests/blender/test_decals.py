"""The ground decals in the .blend: one object per merged mesh, cut out of the atlas.

Runs in the pinned headless Blender only (`scripts/blender/test.sh`).
"""

from __future__ import annotations

from types import SimpleNamespace

import bpy

from decal_builders import footprints
from scatter_site import site
from stb_plus.blender import decals
from stb_plus.decals import decal_dressing
from stb_plus.scatter import ScatterBuild, load_scatter_pack


def _plan() -> SimpleNamespace:
    """A plan whose decals sit round a rock at (30, 30) on the synthetic site."""
    scatter = ScatterBuild(load_scatter_pack(), [], {}, site())
    return SimpleNamespace(decals=decal_dressing(scatter, footprints(), 1.0))


def test_every_decal_mesh_becomes_an_object_with_the_atlas_material() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    plan = _plan()
    created = decals.add_decals(plan)
    assert len(created) == len(plan.decals.meshes) > 0
    assert decals.missing(plan) == []
    assert all(obj.users_collection[0].name == decals.COLLECTION for obj in created)
    material = created[0].data.materials[0]
    kinds = {node.bl_idname for node in material.node_tree.nodes}
    assert {"ShaderNodeTexImage", "ShaderNodeNormalMap"} <= kinds
    assert sum(node.bl_idname == "ShaderNodeTexImage" for node in material.node_tree.nodes) == 2
    assert all(obj.data.materials[0] is material for obj in created)


def test_a_plan_without_decals_adds_nothing_and_missing_reports_absent_objects() -> None:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    assert decals.add_decals(SimpleNamespace(decals=None)) == []
    plan = _plan()
    assert len(decals.missing(plan)) == len(plan.decals.meshes)
