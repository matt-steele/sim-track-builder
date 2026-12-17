"""What a written package costs to draw, counted over every model it lists (FR-17).

Counts the whole package as if every mesh drew at once (the worst view): triangles
and meshes that draw (active, visible and renderable; one draw call each, since a
kn5 mesh has one material), materials, embedded texture bytes (a DDS file's size is
its size in GPU memory) and the largest mesh that draws. Hidden physics meshes
cost nothing to draw, so they are left out of every count but materials.
"""

from __future__ import annotations

from dataclasses import dataclass

from stb_plus.core import Node, TrackPackage

TRIANGLE_CORNERS = 3
"""Indices per triangle in a kn5 mesh's index list."""


@dataclass(frozen=True)
class PackageCost:
    """The counts one package is held to; the fields mirror `Budgets`."""

    drawn_triangles: int
    draw_calls: int
    materials: int
    texture_bytes: int
    mesh_vertices: int
    """Vertices of the largest mesh that draws (0 when none draws)."""
    largest_mesh: str
    """`<model file>/<node>` of that mesh, so a failure names it ('' when none draws)."""


def draws(node: Node) -> bool:
    """True when `node` is a mesh AC1 draws: active, visible and renderable."""
    mesh = node.mesh
    return mesh is not None and node.active and mesh.visible and mesh.renderable


def package_cost(package: TrackPackage) -> PackageCost:
    """The draw cost of `package`, summed over every model it lists."""
    # Step 1: the meshes that draw, with their model file for naming.
    drawn = [
        (f"{model.file}/{node.name}", node)
        for model in package.models
        for node, _ in model.kn5.root.walk()
        if draws(node)
    ]
    # Step 2: totals, and the largest mesh by vertex count (first one wins a tie).
    triangles = sum(len(node.mesh.indices) // TRIANGLE_CORNERS for _, node in drawn if node.mesh)
    largest_name, largest = "", 0
    for name, node in drawn:
        count = len(node.mesh.vertices) if node.mesh is not None else 0
        if count > largest:
            largest_name, largest = name, count
    return PackageCost(
        drawn_triangles=triangles,
        draw_calls=len(drawn),
        materials=sum(len(model.kn5.materials) for model in package.models),
        texture_bytes=sum(len(t.data) for model in package.models for t in model.kn5.textures),
        mesh_vertices=largest,
        largest_mesh=largest_name,
    )
