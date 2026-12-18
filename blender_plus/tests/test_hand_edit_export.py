"""A physics vertex moved by hand fails the export check once the kn5 is written (TP-121)."""

from dataclasses import replace

import pytest

from stb_plus.build import output_problems
from stb_plus.core import read_kn5, write_kn5
from test_build_export import ADDED, HIDDEN, _swap_child, _with_root, exported  # noqa: F401


def _lifted(node, metres):
    """The mesh node with its first vertex `metres` higher."""
    vertices = node.mesh.vertices.copy()
    vertices[0, 1] += metres
    return replace(node, mesh=replace(node.mesh, vertices=vertices))


def _written(package, change):
    """The package with its physics road changed, written to kn5 bytes and read back."""
    moved = _with_root(package, _swap_child("1ROAD0", change))
    model = moved.models[0]
    rewritten = replace(model, kn5=read_kn5(write_kn5(model.kn5)))
    return replace(moved, models=(rewritten,))


@pytest.mark.parametrize("metres", [0.05, -0.001])
def test_a_moved_physics_vertex_fails_the_check(exported, metres):  # noqa: F811
    """However small the move, passthrough names the mesh."""
    before, after, _ = exported
    written = _written(after, lambda node: _lifted(node, metres))
    assert "physics mesh 1ROAD0 changed" in output_problems(before, written, HIDDEN, ADDED)


def test_an_unmoved_physics_mesh_passes_the_same_path(exported):  # noqa: F811
    """The write-and-read path itself changes nothing, so the failure above is the move."""
    before, after, _ = exported
    written = _written(after, lambda node: node)
    assert "physics mesh 1ROAD0 changed" not in output_problems(before, written, HIDDEN, ADDED)
