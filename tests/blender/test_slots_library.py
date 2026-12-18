"""The slots groups and templates come from the versioned .blend library (NFR-24, NFR-22)."""

from __future__ import annotations

import json
from pathlib import Path

import bpy
import pytest

from stb_plus.bake import (
    BLEND_DIR,
    STOCK_SLOTS,
    contract_problems,
    group_name,
    library_problems,
    load_library,
    template_name,
)
from stb_plus.bake.library import BLEND_FILE, LIBRARY_MANIFEST
from stb_plus.blender.bake_slots import slots_material
from stb_plus.blender.slots_build import build_group, write_library
from stb_plus.blender.slots_library import (
    VERSION_PROPERTY,
    _append,
    group_problems,
    library_blend,
    library_group,
    library_template,
    read_contract,
    read_outputs,
)

TERRAIN = "ksMultilayer_fresnel_nm"


@pytest.fixture(autouse=True)
def empty_session() -> None:
    """Each test starts from an empty file, so groups are appended afresh."""
    bpy.ops.wm.read_factory_settings(use_empty=True)


def test_the_committed_file_holds_every_group_to_its_contract_and_template() -> None:
    bpy.ops.wm.open_mainfile(filepath=str(library_blend()))
    for shader in STOCK_SLOTS:
        tree = bpy.data.node_groups[group_name(shader)]
        assert contract_problems(shader, read_contract(tree)) == []
        assert read_outputs(tree) == ("Shader",)
        assert group_problems(shader, tree) == []
        assert tree[VERSION_PROPERTY] == load_library().version
        template = bpy.data.materials[template_name(shader)]
        assert template["stb_shader"] == shader
        [node] = [n for n in template.node_tree.nodes if n.bl_idname == "ShaderNodeGroup"]
        assert node.node_tree == tree


@pytest.mark.parametrize("shader", sorted(STOCK_SLOTS))
def test_a_group_is_appended_once_and_reused(shader: str) -> None:
    tree = library_group(shader)
    assert tree.library is None
    assert library_group(shader) == tree
    assert len([g for g in bpy.data.node_groups if g.name.startswith(group_name(shader))]) == 1


def test_a_template_brings_no_second_copy_of_a_group_already_in_the_file() -> None:
    group = library_group(TERRAIN)
    template = library_template(TERRAIN)
    assert library_template(TERRAIN) == template
    [node] = [n for n in template.node_tree.nodes if n.bl_idname == "ShaderNodeGroup"]
    assert node.node_tree == group
    assert [g.name for g in bpy.data.node_groups] == [group_name(TERRAIN)]


def test_materials_are_copies_of_the_template() -> None:
    first, node = slots_material("stb_test_a", TERRAIN)
    second, _ = slots_material("stb_test_b", TERRAIN)
    assert (first.name, second.name) == ("stb_test_a", "stb_test_b")
    assert not first.use_fake_user
    assert node.node_tree == bpy.data.node_groups[group_name(TERRAIN)]
    assert first.node_tree.nodes is not second.node_tree.nodes


def test_a_name_the_file_lacks_cannot_be_appended() -> None:
    with pytest.raises(ValueError, match="has no node_groups stb_slots_none"):
        _append(library_blend(), "node_groups", "stb_slots_none")


def test_the_writer_makes_a_library_that_passes_its_check(tmp_path: Path) -> None:
    blend = write_library(tmp_path)
    assert blend == tmp_path / BLEND_FILE
    assert library_problems(tmp_path) == []
    assert list(bpy.data.node_groups) == []
    assert list(bpy.data.materials) == []
    assert library_group(TERRAIN, tmp_path).name == group_name(TERRAIN)
    with pytest.raises(ValueError, match="already has stb_slots_ksMultilayer_fresnel_nm"):
        write_library(tmp_path)


def test_a_library_group_that_breaks_its_contract_is_refused(tmp_path: Path) -> None:
    tree = build_group(TERRAIN)
    tree.interface.new_socket("txSnow", in_out="INPUT", socket_type="NodeSocketColor")
    bpy.data.libraries.write(str(tmp_path / BLEND_FILE), {tree}, fake_user=True)
    (tmp_path / LIBRARY_MANIFEST).write_text(
        (BLEND_DIR / LIBRARY_MANIFEST).read_text(encoding="utf-8"), encoding="utf-8"
    )
    bpy.data.node_groups.remove(tree)
    assert json.loads((tmp_path / LIBRARY_MANIFEST).read_text())["file"] == BLEND_FILE
    with pytest.raises(ValueError, match="input txSnow is not in the contract"):
        library_group(TERRAIN, tmp_path)


def test_a_group_with_other_outputs_or_version_has_problems() -> None:
    tree = build_group(TERRAIN)
    tree.interface.new_socket("Mask", in_out="OUTPUT", socket_type="NodeSocketColor")
    tree[VERSION_PROPERTY] = 0
    assert group_problems(TERRAIN, tree) == [
        "outputs are ['Shader', 'Mask (NodeSocketColor)'], the contract says ['Shader']",
        f"library version 0, the code wants {load_library().version}",
    ]
