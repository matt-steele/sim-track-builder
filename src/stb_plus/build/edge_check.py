"""Checks on the kerbs and barriers in the written package (FR-22, FR-7).

Like the road's checks, each tests a consequence: every edge mesh fits AC1's vertex
limit, is graphics only by the naming rules and draws with a stock shader; every
hidden KERB mesh is covered by the kerbs in plan (bar slivers at kerb ends); and every
hidden WALL mesh has a barrier standing along it.
"""

from __future__ import annotations

from stb_plus.build.edge_mesh import EdgeMesh
from stb_plus.build.edges import (
    KERB_SURFACE,
    UNCOVERED_SLACK_M2,
    WALL_COVER_M,
    covered_kerbs,
    covered_walls,
)
from stb_plus.build.kn5_edges import EDGE_GROUP
from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.road_look import STOCK_SHADERS
from stb_plus.core import BUILTIN_SURFACES, MAX_MESH_VERTICES, Node, TrackPackage, classify_mesh


def edge_problems(after: TrackPackage, hidden: list[PhysicsMesh]) -> list[str]:
    """Problems with the edge group in `after`, given the KERB and WALL meshes it hid."""
    # Step 1: the edge group's meshes and the materials they name.
    found = [
        (model.kn5, node)
        for model in after.models
        for group in model.kn5.root.children
        if group.name == EDGE_GROUP
        for node in group.children
        if node.mesh is not None
    ]
    if not found and hidden:
        return [f"physics meshes hidden but no {EDGE_GROUP} group in the output"]
    # Step 2: limits, naming and shaders of each mesh.
    keys = tuple(s.values["KEY"] for s in after.surfaces if "KEY" in s.values) + BUILTIN_SURFACES
    problems = []
    for kn5, node in found:
        assert node.mesh is not None  # why: filtered above
        material = kn5.materials[node.mesh.material_id]
        if len(node.mesh.vertices) > MAX_MESH_VERTICES:
            problems.append(f"edge mesh {node.name} has {len(node.mesh.vertices)} vertices")
        if classify_mesh(node.name, keys).role == "physics":
            problems.append(f"edge mesh {node.name} would be physical")
        if material.shader not in STOCK_SHADERS:
            problems.append(f"edge mesh {node.name} uses {material.shader}, not stock")
    # Step 3: every hidden physics mesh is covered by what was written.
    return problems + cover_problems([_edge_mesh(node) for _, node in found], hidden)


def cover_problems(edges: list[EdgeMesh], hidden: list[PhysicsMesh]) -> list[str]:
    """Hidden KERB and WALL meshes that the written edges do not cover."""
    covered = set(covered_kerbs(edges, [m for m in hidden if m.surface == KERB_SURFACE]))
    covered |= set(covered_walls(edges, hidden))
    return [
        f"physics mesh {m.node.name} is hidden but not covered "
        f"(kerbs: {UNCOVERED_SLACK_M2} m2 slack, walls: {WALL_COVER_M} m)"
        for m in hidden
        if m.node.name not in covered
    ]


def _edge_mesh(node: Node) -> EdgeMesh:
    """A written edge node read back as an `EdgeMesh` (the group is at the origin)."""
    assert node.mesh is not None  # why: only mesh nodes are passed
    vertices = node.mesh.vertices.astype("float64")
    triangles = node.mesh.indices.reshape(-1, 3).astype("int64")
    return EdgeMesh(node.name, "", "", vertices[:, 0:3], vertices[:, 6:8], triangles)
