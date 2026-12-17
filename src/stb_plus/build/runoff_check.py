"""Checks on the run-off in the written package: every hidden run-off mesh is drawn by its copy.

The consequence that matters is that no ground disappears: each RUNOFF, GRAVEL and
SAND physics mesh the export hid has a copy in the run-off group with exactly its
world positions and triangles, so the ground the player sees is the ground the car
drives on. Copies must also be graphics only, fit AC1's vertex limit and draw with
stock shaders whose textures are embedded and readable.
"""

from __future__ import annotations

from collections.abc import Callable

import numpy as np

from stb_plus.build.kn5_runoff import RUNOFF_GROUP
from stb_plus.build.physics import PhysicsMesh
from stb_plus.core import (
    BUILTIN_SURFACES,
    MAX_MESH_VERTICES,
    Kn5,
    Node,
    TrackPackage,
    classify_mesh,
)
from stb_plus.runoff import style_for

MaterialCheck = Callable[[Kn5, list[Node], str], list[str]]
"""Checks one kn5's materials for some nodes; the last argument labels the problems."""


def runoff_problems(
    after: TrackPackage, hidden: list[PhysicsMesh], materials: MaterialCheck
) -> list[str]:
    """Problems with the run-off copies in `after` for the `hidden` run-off physics meshes.

    `materials` checks one kn5's materials for a list of nodes (shaders and textures).
    """
    if not hidden:
        return []
    found = [
        (model.kn5, node)
        for model in after.models
        for group in model.kn5.root.children
        if group.name == RUNOFF_GROUP
        for node in group.children
    ]
    if not found:
        return [f"no {RUNOFF_GROUP} group in the output"]
    copies = {node.name: node for _, node in found}
    keys = tuple(s.values["KEY"] for s in after.surfaces if "KEY" in s.values) + BUILTIN_SURFACES
    problems = [p for node in copies.values() for p in copy_problems(node, keys)]
    for mesh in hidden:
        problems += cover_problems(mesh, copies)
    kn5 = found[0][0]
    return problems + materials(kn5, [node for _, node in found], "run-off")


def copy_problems(node: Node, keys: tuple[str, ...]) -> list[str]:
    """A copy that would be physical or has more vertices than a kn5 mesh may."""
    problems = []
    if classify_mesh(node.name, keys).role == "physics":
        problems.append(f"run-off copy {node.name} would be physical")
    if node.mesh is not None and len(node.mesh.vertices) > MAX_MESH_VERTICES:
        problems.append(f"run-off copy {node.name} has {len(node.mesh.vertices)} vertices")
    return problems


def cover_problems(mesh: PhysicsMesh, copies: dict[str, Node]) -> list[str]:
    """Problems when the hidden `mesh` has no copy with its exact positions and triangles."""
    style = style_for(mesh.surface)
    name = (style.prefix if style else "") + mesh.node.name
    copy = copies.get(name)
    if copy is None or copy.mesh is None or mesh.node.mesh is None:
        return [f"physics mesh {mesh.node.name} is hidden but has no run-off copy {name}"]
    # why: the copies sit under an identity dummy at the root, so local is world.
    same = np.array_equal(copy.mesh.positions, mesh.world_positions().astype(np.float32))
    same = same and np.array_equal(copy.mesh.indices, mesh.node.mesh.indices)
    return [] if same else [f"run-off copy {name} does not match {mesh.node.name}"]
