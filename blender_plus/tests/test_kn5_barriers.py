"""The editor's barrier meshes get polished materials, and no geometry changes (TP-FR-45)."""

from dataclasses import replace

import numpy as np

from stb_plus.build.barrier_look import (
    POLISHED_PARTS,
    SHEET_BAND_MAX_V,
    URETHANE_COLOURS,
    urethane_material,
    urethane_texture,
)
from stb_plus.build.edge_look import default_edge_look
from stb_plus.build.kn5_barriers import polish_kn5, with_polished_barriers
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.stage_barriers import barriers_stage
from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Material, Mesh, Node, check_dds

LOOK = default_edge_look()


def _material(name: str) -> Material:
    return Material(name, "ksPerPixel", 0, False, 0, {}, {"txDiffuse": f"{name}.dds"})


def _mesh(v_values: list[float], material_id: int) -> Mesh:
    """Two-triangle-per-v mesh: a quad per entry, facing +z, at x = index."""
    vertices, indices = [], []
    for k, v in enumerate(v_values):
        for dx, dy in ((0, 0), (1, 0), (1, 1), (0, 1)):
            vertices.append([k + dx, dy, 0, 0, 0, 1, 0.5, v, 1, 0, 0])
        base = 4 * k
        indices += [base, base + 1, base + 2, base, base + 2, base + 3]
    return Mesh(
        True, True, False, np.array(vertices, dtype=np.float32), np.array(indices, np.uint16),
        material_id, 0, 0.0, 0.0, (0.0, 0.0, 0.0, 1.0), True,
    )  # fmt: skip


def _kn5(names: list[str], nodes: list[tuple[str, Mesh]]) -> Kn5:
    root = Node(
        NODE_DUMMY, "root", True,
        children=tuple(Node(NODE_MESH, n, True, mesh=m) for n, m in nodes),
    )  # fmt: skip
    return Kn5(6, None, (), tuple(_material(n) for n in names), root)


def _model(kn5: Kn5) -> PolishedModel:
    return PolishedModel("model.kn5", kn5)


def test_a_kn5_without_barriers_is_returned_as_it_is():
    kn5 = _kn5(["road"], [("ROAD", _mesh([0.5], 0))])
    assert polish_kn5(kn5, LOOK) is kn5
    editor_box = _kn5(["wall_armco"], [("01WALL1", _mesh([0.5], 0))])
    assert polish_kn5(editor_box, LOOK) is editor_box  # why: a collision box, not detail


def test_rails_get_galvanised_steel_with_metre_uvs_and_the_same_positions():
    mesh = _mesh([0.04], 0)
    kn5 = _kn5(["wall_armco"], [("WALLDETAIL01_1", mesh)])
    out = polish_kn5(kn5, LOOK)
    node = out.root.children[0]
    assert out.materials[node.mesh.material_id].name == "polish_steel"
    assert {t.name for t in out.textures} >= {"polish_steel_diff.dds", "polish_steel_nm.dds"}
    assert np.array_equal(node.mesh.vertices[:, 0:3], mesh.vertices[:, 0:3])
    # Facing +z, so u runs along x and v up, scaled by the steel's repeat length.
    tile = LOOK.pack.textures["steel"].tile_m
    assert np.allclose(node.mesh.vertices[:, 6], mesh.vertices[:, 0] / tile)
    assert np.allclose(node.mesh.vertices[:, 7], mesh.vertices[:, 1] / tile)


def test_a_tyre_wall_mesh_splits_into_black_urethane_steel_bolts_and_rubber():
    mesh = _mesh([0.25, 0.75, 0.45, 0.25], 0)
    kn5 = _kn5(["wall_tyrewall"], [("WALLDETAIL02_1", mesh)])
    out = polish_kn5(kn5, LOOK)
    first, bolts, second = out.root.children
    names = [out.materials[n.mesh.material_id].name for n in (first, bolts, second)]
    assert names == ["polish_urethane_black", "polish_steel", "polish_tyres"]
    assert first.name == "WALLDETAIL02_1"
    assert second.name == "WALLDETAIL02_1p2"
    # Two facing quads, one bolt quad and one tyre quad: nothing lost or added.
    assert len(first.mesh.indices) == 12
    assert len(second.mesh.indices) == 6
    assert len(bolts.mesh.indices) == 6
    assert len(first.mesh.vertices) == 8
    assert np.all(first.mesh.vertices[:, 7] < SHEET_BAND_MAX_V)
    assert all(m.mesh.indices.max() < len(m.mesh.vertices) for m in (first, bolts, second))


def test_diffusion_layers_are_red_and_grey_urethane():
    kn5 = _kn5(
        ["wall_standoff", "wall_crash"],
        [("WALLDETAIL03_1", _mesh([0.25], 0)), ("WALLDETAIL03_2", _mesh([0.25], 1))],
    )
    out = polish_kn5(kn5, LOOK)
    used = [out.materials[n.mesh.material_id].name for n in out.root.children]
    assert used == ["polish_urethane_red", "polish_urethane_grey"]
    assert {"polish_urethane_red.dds", "polish_urethane_grey.dds"} <= {t.name for t in out.textures}


def test_an_existing_polished_material_is_reused_not_added_twice():
    kn5 = _kn5(
        ["wall_armco", "wall_tyrewall"],
        [("WALLDETAIL01_1", _mesh([0.04], 0)), ("WALLDETAIL02_1", _mesh([0.75], 1))],
    )
    out = polish_kn5(kn5, LOOK)
    names = [m.name for m in out.materials]
    assert len(names) == len(set(names))
    textures = [t.name for t in out.textures]
    assert len(textures) == len(set(textures))
    # A second pass finds nothing of the editor's left and changes nothing.
    again = polish_kn5(out, LOOK)
    assert again.root.children[0].mesh.material_id == out.root.children[0].mesh.material_id


def test_only_models_with_barriers_are_replaced():
    plain = _model(_kn5(["road"], [("ROAD", _mesh([0.5], 0))]))
    walls = _model(_kn5(["wall_crash"], [("WALLDETAIL01_1", _mesh([0.25], 0))]))
    out = with_polished_barriers([plain, walls], LOOK)
    assert out[0] is plain
    assert out[1] is not walls


def test_the_stage_ships_the_pack_licence_only_when_something_changed():
    plain = _model(_kn5(["road"], [("ROAD", _mesh([0.5], 0))]))
    walls = _model(_kn5(["wall_crash"], [("WALLDETAIL01_1", _mesh([0.25], 0))]))
    models, files = barriers_stage([plain], None)
    assert models == [plain]
    assert files == {}
    models, files = barriers_stage([walls], None)
    assert models[0] is not walls
    assert files


def test_every_editor_material_has_polished_parts_and_a_known_look():
    for parts in POLISHED_PARTS.values():
        for part in parts:
            if part.material.startswith("polish_urethane_"):
                assert part.material.removeprefix("polish_urethane_") in URETHANE_COLOURS
            else:
                assert part.boxed


def test_urethane_textures_are_valid_mipmapped_dds_in_their_colour():
    for variant in URETHANE_COLOURS:
        texture = urethane_texture(variant)
        assert check_dds(texture.data).width == 64
        material = urethane_material(variant)
        assert material.samplers["txDiffuse"] == texture.name
        assert not material.alpha_tested
    assert urethane_texture("red").data == urethane_texture("red").data  # deterministic


def test_replace_keeps_a_frozen_mesh_untouched():
    mesh = _mesh([0.04], 0)
    kn5 = _kn5(["wall_armco"], [("WALLDETAIL01_1", mesh)])
    polish_kn5(kn5, LOOK)
    assert np.array_equal(mesh.vertices[:, 6], np.full(4, 0.5, dtype=np.float32))
    assert replace(mesh).material_id == 0
