"""A preset's LOD distances on the project's own kn5 groups only (T-37, FR-16)."""

from dataclasses import replace

import numpy as np

from stb_plus.core import NODE_DUMMY, NODE_MESH, Kn5, Mesh, Node
from stb_plus.presets import ALWAYS_DRAWN, Budgets, Preset, lod_out_m, with_lods

BUDGETS = Budgets(1, 1, 1, 1, 1, 1, 1)


def _mesh(radius: float, lod_out: float = 0.0) -> Mesh:
    """A one-triangle mesh with a bounding sphere of `radius`."""
    return Mesh(
        cast_shadows=True,
        visible=True,
        transparent=False,
        vertices=np.zeros((3, 11), dtype=np.float32),
        indices=np.array([0, 1, 2], dtype=np.uint16),
        material_id=0,
        layer=0,
        lod_in=0.0,
        lod_out=lod_out,
        sphere=(0.0, 0.0, 0.0, radius),
        renderable=True,
    )


def _group(name: str, *meshes: Mesh, raw: bytes = b"") -> Node:
    """A dummy called `name` holding one mesh node per mesh, one level down a sub-dummy."""
    nodes = tuple(Node(NODE_MESH, f"{name}_{i}", True, mesh=m) for i, m in enumerate(meshes))
    inner = Node(NODE_DUMMY, f"{name}_inner", True, matrix=np.identity(4), children=nodes)
    return Node(NODE_DUMMY, name, True, raw=raw, matrix=np.identity(4), children=(inner,))


def _kn5(*groups: Node) -> Kn5:
    root = Node(NODE_DUMMY, "root", True, raw=b"root", matrix=np.identity(4), children=groups)
    return Kn5(6, None, (), (), root)


def _lods(kn5: Kn5, group: str) -> list[tuple[float, float]]:
    """(lod_in, lod_out) of every mesh under the top-level group `group`."""
    top = next(node for node in kn5.root.children if node.name == group)
    return [(n.mesh.lod_in, n.mesh.lod_out) for n, _ in top.walk() if n.mesh is not None]


def test_listed_groups_draw_to_the_distance_past_their_sphere():
    preset = Preset("low", {"polish_edges": 500.0, "polish_road": 0.0}, BUDGETS)
    kn5 = _kn5(_group("polish_edges", _mesh(20.0), _mesh(150.0)), _group("polish_road", _mesh(9)))
    out = with_lods(kn5, preset)
    # A 300 m wall (radius 150) still draws while the camera is 500 m from its end.
    assert _lods(out, "polish_edges") == [(0.0, 520.0), (0.0, 650.0)]
    assert _lods(out, "polish_road") == [(0.0, ALWAYS_DRAWN)]
    assert out.root.raw == b"root"


def test_unlisted_and_editor_groups_are_untouched():
    # The editor's nodes keep their records byte for byte; an unlisted group of ours
    # (scatter before it has a row) keeps the distances it was built with.
    preset = Preset("low", {"polish_edges": 500.0}, BUDGETS)
    editor = _group("trees", _mesh(5.0, lod_out=0.0), raw=b"editor")
    ours = _group("polish_scatter_grass", _mesh(5.0, lod_out=120.0))
    kn5 = _kn5(editor, ours)
    out = with_lods(kn5, preset)
    assert out.root.children[0] is editor
    assert out.root.children[1] is ours


def test_editor_group_named_in_a_preset_is_still_untouched():
    # Only polish_* groups are ever changed, even if a preset somehow lists another.
    editor = _group("trees", _mesh(5.0))
    out = with_lods(_kn5(editor), Preset("low", {"trees": 10.0}, BUDGETS))
    assert out.root.children[0] is editor


def test_lod_out_m_keeps_always_drawn():
    assert lod_out_m(0.0, 30.0) == ALWAYS_DRAWN
    assert lod_out_m(100.0, 30.0) == 130.0


def test_meshes_keep_every_other_field():
    mesh = _mesh(10.0)
    out = with_lods(_kn5(_group("polish_edges", mesh)), Preset("x", {"polish_edges": 1}, BUDGETS))
    (written,) = [n.mesh for n, _ in out.root.walk() if n.mesh is not None]
    assert written.vertices is mesh.vertices
    assert written.indices is mesh.indices
    assert replace(written, vertices=None, indices=None) == replace(
        mesh, lod_out=11.0, vertices=None, indices=None
    )


def test_far_variant_takes_over_where_the_near_one_stops():
    # T-50, FR-16: the low variant draws from the preset distance exactly; the high
    # one stops past its sphere; a far group with lodOut 0 stays drawn at any distance.
    preset = Preset(
        "x",
        {"polish_props": 200.0, "polish_props_lod1": 800.0, "polish_structures_lod1": 0.0},
        BUDGETS,
        {"polish_props_lod1": 200.0, "polish_structures_lod1": 400.0},
    )
    kn5 = _kn5(
        _group("polish_props", _mesh(2.0)),
        _group("polish_props_lod1", _mesh(2.0)),
        _group("polish_structures_lod1", _mesh(10.0)),
    )
    out = with_lods(kn5, preset)
    assert _lods(out, "polish_props") == [(0.0, 202.0)]
    assert _lods(out, "polish_props_lod1") == [(200.0, 802.0)]
    assert _lods(out, "polish_structures_lod1") == [(400.0, ALWAYS_DRAWN)]


def test_near_and_far_variants_never_leave_a_gap_with_unequal_radii():
    # Reviewer on #41: with lodIn = d + r_far a far mesh bigger than its near one
    # left r_far - r_near metres where neither drew. Now the far one always starts
    # at or before the near one stops.
    preset = Preset(
        "x",
        {"polish_props": 200.0, "polish_props_lod1": 800.0},
        BUDGETS,
        {"polish_props_lod1": 200.0},
    )
    for near_r, far_r in ((1.0, 30.0), (30.0, 1.0), (0.0, 0.0)):
        kn5 = _kn5(_group("polish_props", _mesh(near_r)), _group("polish_props_lod1", _mesh(far_r)))
        out = with_lods(kn5, preset)
        ((_, near_out),) = _lods(out, "polish_props")
        ((far_in, _),) = _lods(out, "polish_props_lod1")
        assert far_in <= near_out, (near_r, far_r)
