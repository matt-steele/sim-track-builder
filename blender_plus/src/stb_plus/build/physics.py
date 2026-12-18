"""The physics meshes of a track package: which they are, their hashes, their surface.

Physics meshes are never modified (CLAUDE.md, hard rule 3). This module only
reads them: it lists them with the SHA-256 of each node's kn5 record, so the output
can be checked against the input, and gathers the driving surface's triangles for
the conformance check.
"""

from __future__ import annotations

import hashlib
import struct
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
NAME_LENGTH_AT = 4
"""Offset of the name's byte length in a node record (after the i32 node type)."""
FLAGS_AFTER_NAME = 6
"""Bytes from the end of the name to the `visible` flag: child count i32, active, shadows."""


def render_flags_masked(raw: bytes) -> bytes:
    """A mesh record with its `visible` and `renderable` flags set to zero.

    Matt's decision (docs/decisions/): the export may hide physics meshes by
    clearing these two flags; every other byte must pass through unchanged.
    """
    # Step 1: find the `visible` byte, which follows the length-prefixed name.
    (name_length,) = struct.unpack_from("<i", raw, NAME_LENGTH_AT)
    visible_at = NAME_LENGTH_AT + 4 + name_length + FLAGS_AFTER_NAME
    # Step 2: clear it and the last byte of the record, `renderable`.
    masked = bytearray(raw)
    masked[visible_at] = 0
    masked[-1] = 0
    return bytes(masked)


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

    @property
    def passthrough_sha256(self) -> str:
        """SHA-256 of the record with the render flags masked: what passthrough checks."""
        return hashlib.sha256(render_flags_masked(self.node.raw)).hexdigest()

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


def surface_keys(package: TrackPackage) -> tuple[str, ...]:
    """The package's surface keys plus AC's built-in ones (what names a physics mesh)."""
    return tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values) + BUILTIN_SURFACES


def physics_meshes(package: TrackPackage) -> list[PhysicsMesh]:
    """Every physics mesh in the package, in node order."""
    keys = surface_keys(package)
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
    """Mesh name to passthrough SHA-256 (render flags masked), for the passthrough check.

    Names must be unique: the output is matched to the input by name, so two meshes
    with one name would collapse and a change to either could go unseen.
    """
    manifest: dict[str, str] = {}
    for mesh in meshes:
        if mesh.node.name in manifest:
            raise ValueError(f"duplicate physics mesh name {mesh.node.name}")
        manifest[mesh.node.name] = mesh.passthrough_sha256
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
