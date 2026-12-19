"""Props in the build plan, the kn5 and the written package (T-57, T-273; FR-25, FR-13, NFR-7)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.build import (
    ROAD_GROUP,
    export_package,
    physics_meshes,
    prepare,
    props_look,
    props_objects,
    road_edges,
    track_dressing,
    with_props,
)
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_props import props_kn5, props_node
from stb_plus.build.package_compose import hidden_meshes
from stb_plus.build.props_look import FLAT_TEXTURE, blended, pack_texture, resolve
from stb_plus.core import load_package, open_source
from stb_plus.core.source import FolderSource
from stb_plus.library import LOW_SUFFIX, SamplerSource
from stb_plus.scatter import placed
from test_build_kn5_export import _document
from test_build_scatter import _package


def _item(kind, at, size, turn=0.0):
    """A decor item with a base centre `at` (x, z), a size (w, d, h) and a drawn box."""
    return {
        "id": f"{kind}-1", "kind": kind, "position": [at[0], 0.3, at[1]], "rotationDeg": turn,
        "widthM": size[0], "depthM": size[1], "heightM": size[2], "meshes": [f"STRUCT_{kind}"],
    }  # fmt: skip


def _decor_document(extra=()):
    """The demo road with a gantry over it, a post beside it and a building that has no art."""
    decor = [
        _item("gantry", (4.0, 5.0), (16.0, 1.0, 6.0), 90.0),
        _item("marshalPost", (4.0, 20.0), (3.0, 3.0, 3.0)),
        _item("building", (4.0, -20.0), (4.0, 4.0, 4.0)),
    ]
    return _document() | {"decor": [*decor, *extra]}


def _plan(tmp_path, extra=()):
    return prepare(_decor_document(extra), _package(tmp_path))


def _written(tmp_path):
    """The decor demo exported: (plan, report, the package read back)."""
    package = _package(tmp_path)
    plan = prepare(_decor_document(), package)
    report = export_package(plan, package, FolderSource(tmp_path / "demo"), tmp_path / "out")
    return plan, report, load_package(open_source(report.folder))


def test_the_plan_places_props_and_keeps_scatter_off_them(tmp_path):
    plan = _plan(tmp_path)
    assert plan.props.placement.counts() == {"gantry": 1, "marshalPost": 1}
    assert plan.props.problems() == []
    assert plan.props.placement.skipped == {"building": 1}
    occupied = plan.props.placement.occupied
    for mesh in plan.scatter.meshes:
        gaps = np.linalg.norm(mesh.positions[:, None, [0, 2]] - occupied[None], axis=2)
        assert gaps.min() > 0.0
    objects = props_objects(plan)
    assert [o.name for o in objects] == [m.name for m in plan.props.meshes]
    assert {o.tags["stb_role"] for o in objects} == {"props"}
    assert props_objects(replace(plan, props=None)) == []


def test_dressing_and_road_edges(tmp_path):
    plan = _plan(tmp_path)
    edges = road_edges(plan.grid)
    assert edges.shape == (len(plan.grid.s), 2, 2)
    np.testing.assert_array_equal(edges[:, 1], plan.grid.positions[:, -1, [0, 2]])
    props, scatter, service = track_dressing(
        _decor_document(), plan.grid, physics_meshes(_package(tmp_path)), None
    )
    assert props.placement.counts() == plan.props.placement.counts()
    # The dressing chooses the scatter; the build places it once, on its final ground.
    assert not scatter.placed
    assert placed(scatter).counts.keys() == plan.scatter.counts.keys()
    assert service.length_m == plan.service.length_m


def test_the_look_has_one_stock_material_per_catalogue_material(tmp_path):
    plan = _plan(tmp_path)
    look = props_look(plan.props)
    used = list(dict.fromkeys(m.material for m in plan.props.meshes))
    assert [m.name for m in look.materials] == [f"polish_props_{u}" for u in used]
    for material in look.materials:
        assert set(material.samplers.values()) <= set(look.textures)
        assert material.sampler_slots["txDiffuse"] == 0
    assert look.diffuse(used[0]).startswith(b"DDS ")
    assert "LICENSES/surfaces_structures.txt" in look.licences


def test_resolve_reads_every_source_kind(tmp_path):
    catalogue = _plan(tmp_path).props.catalogue
    licences = {}
    flat = resolve(catalogue, SamplerSource(flat=(10, 20, 30, 255)), licences)
    assert flat.name == FLAT_TEXTURE.format(10, 20, 30, 255)
    clear = resolve(catalogue, SamplerSource(flat=(10, 20, 30, 0)), licences)
    assert clear.data[84:88] == b"DXT5"
    sign = resolve(catalogue, SamplerSource(generated="distance_100"), licences)
    assert sign.data.startswith(b"DDS ")
    steel = resolve(catalogue, SamplerSource(style_pack="tier2_edges", role="steel"), licences)
    assert steel.name == "polish_lib_tier2_edges_steel.dds"
    assert "LICENSES/tier2_edges.txt" in licences
    with pytest.raises(ValueError, match="cannot draw"):
        resolve(catalogue, SamplerSource(track="macro"), licences)
    with pytest.raises(KeyError, match="no texture role"):
        pack_texture(catalogue.pack_folder("surfaces_structures"), "nothing")


def test_with_props_adds_one_group_per_library_group(tmp_path):
    plan = _plan(tmp_path)
    package = _package(tmp_path)
    model = PolishedModel(package.models[0].file, package.models[0].kn5)
    look = props_look(plan.props)
    with pytest.raises(ValueError, match="no model holds"):
        with_props([model], plan.props, look)
    road = replace(
        model,
        kn5=replace(
            model.kn5,
            root=replace(
                model.kn5.root,
                children=(*model.kn5.root.children, replace(model.kn5.root, name=ROAD_GROUP)),
            ),
        ),
    )
    out = with_props([road], plan.props, look)[0].kn5
    groups = [c.name for c in out.root.children][-4:]
    assert sorted(groups) == sorted(
        [
            "polish_structures",
            "polish_structures" + LOW_SUFFIX,
            "polish_props",
            "polish_props" + LOW_SUFFIX,
        ]
    )
    assert with_props([road], None, look) == [road]
    with pytest.raises(ValueError, match="already has"):
        props_kn5(out, plan.props.meshes, look)
    node = props_node(plan.props.meshes[0], 7)
    assert node.mesh.material_id == 7
    assert node.mesh.vertices.shape[1] == 11
    assert node.mesh.cast_shadows
    assert not node.mesh.transparent
    decal = props_node(plan.props.meshes[0], 7, decal=True)
    assert not decal.mesh.cast_shadows
    assert decal.mesh.transparent


def test_contact_shadows_blend_without_writing_depth_and_the_rest_stay_opaque(tmp_path):
    # T-60: the decal is ksPerPixelAlpha, blended, no alpha test, depth read only.
    look = props_look(_plan(tmp_path).props)
    shadow = look.material("prop_contact_shadow")
    assert shadow.shader == "ksPerPixelAlpha"
    assert blended(shadow)
    assert shadow.depth_mode == 1
    assert shadow.alpha_tested is False
    assert not any(blended(m) for m in look.materials if m is not shadow)


def test_the_export_carries_the_props_and_their_licences(tmp_path):
    plan, report, after = _written(tmp_path)
    assert report.passed, report.problems
    assert report.props == plan.props.placement.counts()
    assert report.as_dict()["props"] == report.props
    names = [c.name for c in after.models[0].kn5.root.children]
    assert "polish_structures" in names
    assert (report.folder / "LICENSES" / "surfaces_structures.txt").is_file()
    reread = load_package(open_source(report.folder))
    assert any(m.name.startswith("polish_props_") for m in reread.models[0].kn5.materials)


def test_the_placed_props_hide_the_editors_drawn_boxes_and_leave_the_rest(tmp_path):
    plan = _plan(tmp_path)
    assert plan.props.replaced_meshes() == ["STRUCT_gantry", "STRUCT_marshalPost"]
    assert set(hidden_meshes(plan, physics_meshes(_package(tmp_path)), _package(tmp_path))) >= {
        "STRUCT_gantry",
        "STRUCT_marshalPost",
    }
    assert "STRUCT_building" not in plan.props.replaced_meshes()


def test_a_prop_over_the_road_is_a_warning_not_a_problem(tmp_path):
    assert _plan(tmp_path).props.warnings() == []
    plan = _plan(tmp_path, [_item("cone", (4.0, 5.0), (0.4, 0.4, 0.7))])
    assert plan.props.problems() == []
    assert any("keep-out" in w for w in plan.props.warnings())
