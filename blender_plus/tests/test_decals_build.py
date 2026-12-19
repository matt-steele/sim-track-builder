"""The decal dressing as a build: the scatter build it returns, the objects and the kn5 stage."""

from dataclasses import replace
from types import SimpleNamespace

import numpy as np

from decal_builders import footprints
from scatter_site import site
from stb_plus.build import ROAD_GROUP, decals_objects
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_scatter import MATERIAL_FORMAT
from stb_plus.build.stage_decals import decals_stage
from stb_plus.core import NODE_DUMMY, Node
from stb_plus.decals import decal_dressing
from stb_plus.scatter import ScatterBuild, load_scatter_pack
from stb_plus.scatter.merge import group_name
from test_build_scatter import _package


def road_models(tmp_path):
    """The demo package's first model, holding an (empty) polished road group."""
    kn5 = _package(tmp_path).models[0].kn5
    road = Node(NODE_DUMMY, ROAD_GROUP, True, matrix=np.identity(4))
    root = replace(kn5.root, children=(*kn5.root.children, road))
    return [PolishedModel("demo.kn5", replace(kn5, root=root))]


def _scatter():
    """A scatter build with the desert pack on the synthetic site, nothing placed."""
    return ScatterBuild(load_scatter_pack(), [], {}, site())


def test_the_dressing_is_a_scatter_build_of_decal_meshes_sharing_pack_and_site():
    scatter = _scatter()
    dressed = decal_dressing(scatter, footprints(), 1.0)
    assert dressed is not None
    assert dressed.pack is scatter.pack
    assert dressed.site is scatter.site
    assert dressed.counts["decal"] == sum(m.instances for m in dressed.meshes) > 0
    assert dressed.layer is None
    assert dressed.placed


def test_no_rules_or_no_footprints_or_no_room_gives_none():
    scatter = _scatter()
    bare = replace(scatter, pack=replace(scatter.pack, decals=None))
    assert decal_dressing(bare, footprints(), 1.0) is None
    assert decal_dressing(scatter, {}, 1.0) is None
    assert decal_dressing(scatter, footprints(0.0, 0.0), 1.0) is None  # on the road


def test_the_blender_objects_carry_the_decal_role_and_texture_tags():
    dressed = decal_dressing(_scatter(), footprints(), 1.0)
    plan = SimpleNamespace(decals=dressed)
    objects = decals_objects(plan)
    assert len(objects) == len(dressed.meshes)
    assert objects[0].tags == {"stb_role": "decals", "stb_kind": "decal", "stb_texture": "decal"}
    assert decals_objects(SimpleNamespace(decals=None)) == []


def test_the_stage_adds_a_decal_group_with_an_alpha_tested_normal_mapped_material(tmp_path):
    dressed = decal_dressing(_scatter(), footprints(), 1.0)
    models, licences = decals_stage(
        road_models(tmp_path), SimpleNamespace(plan=SimpleNamespace(decals=dressed))
    )
    kn5 = next(
        m.kn5 for m in models if any(c.name == group_name("decal") for c in m.kn5.root.children)
    )
    material = next(m for m in kn5.materials if m.name == MATERIAL_FORMAT.format("decal"))
    assert material.shader == "ksPerPixelAT_NM"
    assert material.alpha_tested
    assert set(material.samplers) == {"txDiffuse", "txNormal"}
    group = next(c for c in kn5.root.children if c.name == group_name("decal"))
    assert all(not c.mesh.cast_shadows for c in group.children)
    assert licences
    assert np.isfinite(group.children[0].mesh.sphere).all()


def test_the_stage_leaves_a_plan_without_decals_alone(tmp_path):
    models = road_models(tmp_path)
    out, licences = decals_stage(models, SimpleNamespace(plan=SimpleNamespace(decals=None)))
    assert out is models
    assert licences == {}
