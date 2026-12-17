"""The physics meshes of a track package: which they are, their hashes, their surface.

Physics meshes are never modified (docs/SCOPE-RULES.md, rule 3). This module only
reads them: it lists them with the SHA-256 of each node's kn5 record, so the output
can be checked against the input, and gathers the driving surface's triangles for
the conformance check.
"""

from __future__ import annotations

import hashlib
from dataclasses import dataclass

import numpy as np

from stb_plus.core import (
    BUILTIN_SURFACES,
    Node,
    PlacedModel,
    SurfaceIndex,
    TrackPackage,
    classify_mesh,
    triangles_of,
)

DRIVING_SURFACES = ("ROAD", "KERB")
"""Surface keys the visual road is laid on and checked against."""


@dataclass(frozen=True)
class PhysicsMesh:
    """One physics mesh: its node, model file, world matrix and surface key."""

    node: Node
    model: str
    world: np.ndarray
    surface: str

    @property
    def record_sha256(self) -> str:
        """SHA-256 of the node's own kn5 record; it must be the same after export."""
        return hashlib.sha256(self.node.raw).hexdigest()

    def world_positions(self) -> np.ndarray:
        """Vertex positions in world space, shape (n, 3)."""
        assert self.node.mesh is not None  # why: built only from mesh nodes
        local = self.node.mesh.positions.astype(np.float64)
        return np.asarray((np.c_[local, np.ones(len(local))] @ self.world)[:, :3])


def require_origin(model: PlacedModel) -> None:
    """Refuse a model placed away from the origin, until placement is applied.

    The build reads world positions from the kn5 alone; a models.ini POSITION or
    ROTATION other than zero would put meshes in the wrong place without a word.
    """
    if any(model.position) or any(model.rotation):
        raise ValueError(f"{model.file}: non-zero POSITION or ROTATION is not supported yet")


def physics_meshes(package: TrackPackage) -> list[PhysicsMesh]:
    """Every physics mesh in the package, in node order."""
    keys = tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values)
    keys += BUILTIN_SURFACES
    found = []
    for model in package.models:
        # Step 1: only models at the origin, since placement is not applied.
        require_origin(model)
        # Step 2: keep the mesh nodes whose names mark them as physics.
        for node, world in model.kn5.root.walk():
            if node.mesh is None:
                continue
            name = classify_mesh(node.name, keys)
            if name.role == "physics" and name.surface is not None:
                found.append(PhysicsMesh(node, model.file, world, name.surface))
    return found


def physics_manifest(meshes: list[PhysicsMesh]) -> dict[str, str]:
    """Mesh name to record SHA-256, for the passthrough check.

    Names must be unique: the output is matched to the input by name, so two meshes
    with one name would collapse and a change to either could go unseen.
    """
    manifest: dict[str, str] = {}
    for mesh in meshes:
        if mesh.node.name in manifest:
            raise ValueError(f"duplicate physics mesh name {mesh.node.name}")
        manifest[mesh.node.name] = mesh.record_sha256
    return manifest


def driving_surface(
    meshes: list[PhysicsMesh], surfaces: tuple[str, ...] = DRIVING_SURFACES
) -> SurfaceIndex:
    """A height index over the physics meshes on the given surfaces."""
    parts = [
        triangles_of(mesh.world_positions(), mesh.node.mesh.indices)
        for mesh in meshes
        if mesh.surface in surfaces and mesh.node.mesh is not None
    ]
    if not parts:
        raise ValueError(f"no physics mesh on {', '.join(surfaces)}")
    return SurfaceIndex(np.concatenate(parts))


def passthrough_problems(before: dict[str, str], after: dict[str, str]) -> list[str]:
    """Every physics mesh that is missing, new or changed between two manifests."""
    problems = [f"missing physics mesh {name}" for name in sorted(before.keys() - after.keys())]
    problems += [f"new physics mesh {name}" for name in sorted(after.keys() - before.keys())]
    problems += [
        f"physics mesh {name} changed"
        for name in sorted(before.keys() & after.keys())
        if before[name] != after[name]
    ]
    return problems
