"""The scatter's Geometry Nodes group: its contract, and the scene's result taken back (T-118).

In the `.blend`, each merged scatter mesh is a cloud of points (one per instance,
carrying its variant, turn and scale as attributes) with the `STB Scatter
Instances` group on it, which puts the pack's models on the points. A person can
thin it (`Density`), resize it (`Scale`), move, add or delete points, or swap a
model, and the kn5 follows: the build reads every scatter object's evaluated mesh
back (`scene_mesh`).

An untouched scene builds exactly what the plan placed: a mesh read back within
`SAME_WITHIN_M` of the plan's (same vertex and triangle counts) keeps the plan's
numbers to the bit, as terrain inputs do, since Blender holds 32-bit floats.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

import numpy as np

from stb_plus.scatter.merge import ScatterMesh

NODE_GROUP = "STB Scatter Instances"
"""The Geometry Nodes group on every scatter point cloud."""
VARIANT, YAW, SCALE, KEEP, INDEX = "stb_variant", "stb_yaw", "stb_scale", "stb_keep", "stb_index"
"""Point attributes: model index, turn about up (Blender's frame, radians), uniform
scale, a stable random number in [0, 1) the `Density` input compares, and the
instance's number (it reaches the realised vertices, so instances can be counted)."""
SAME_WITHIN_M = 1e-3
"""A read-back mesh this close to the plan's (positions, metres; normals and UVs alike)
counts as unchanged."""
KEEP_SEED = 20261218
"""Seed of the `stb_keep` numbers: the same points thin the same way on every build."""


@dataclass(frozen=True)
class NodeInput:
    """One input of the group: name, socket type, range and default (None: no value)."""

    name: str
    socket: str
    low: float | None = None
    high: float | None = None
    default: float | None = None


NODE_CONTRACT = (
    NodeInput("Geometry", "NodeSocketGeometry"),
    NodeInput("Models", "NodeSocketCollection"),
    NodeInput("Density", "NodeSocketFloat", 0.0, 1.0, 1.0),
    NodeInput("Scale", "NodeSocketFloat", 0.1, 4.0, 1.0),
)
"""The inputs of `NODE_GROUP`, in order; its one output is the realised Geometry."""


@dataclass(frozen=True)
class ReadMesh:
    """A scatter object's evaluated mesh, in the kn5 frame, one value per vertex."""

    positions: np.ndarray
    triangles: np.ndarray
    uvs: np.ndarray
    normals: np.ndarray
    instances: int


def keep_numbers(count: int) -> np.ndarray:
    """`count` stable numbers in [0, 1) for the points' `stb_keep`."""
    return np.random.default_rng(KEEP_SEED).random(count)


def node_contract_problems(found: tuple[NodeInput, ...]) -> list[str]:
    """What differs between the inputs `found` on a group and `NODE_CONTRACT`; empty when equal."""
    problems = [
        f"input {i}: {have} where the contract says {want}"
        for i, (have, want) in enumerate(zip(found, NODE_CONTRACT, strict=False))
        if have != want
    ]
    if len(found) != len(NODE_CONTRACT):
        problems.append(f"{len(found)} inputs where the contract has {len(NODE_CONTRACT)}")
    return problems


def scene_mesh(mesh: ScatterMesh, read: ReadMesh) -> ScatterMesh:
    """`mesh` as the scene holds it: unchanged within `SAME_WITHIN_M`, else the scene's.

    Normals come back only when the plan's mesh carried its own.
    """
    if _same(mesh, read):
        return mesh
    return replace(
        mesh,
        instances=read.instances,
        positions=read.positions.astype(np.float64),
        triangles=read.triangles.astype(np.int64),
        uvs=read.uvs.astype(np.float64),
        normals=None if mesh.normals is None else read.normals.astype(np.float64),
        layout=None,
    )


def _same(mesh: ScatterMesh, read: ReadMesh) -> bool:
    """True when `read` holds `mesh`'s triangles and its vertices within `SAME_WITHIN_M`."""
    if read.positions.shape != mesh.positions.shape:
        return False
    if read.triangles.shape != mesh.triangles.shape:
        return False
    if not np.array_equal(read.triangles, mesh.triangles):
        return False
    pairs = [(read.positions, mesh.positions), (read.uvs, mesh.uvs)]
    if mesh.normals is not None:
        pairs.append((read.normals, mesh.normals))
    return all(np.abs(a - b).max(initial=0.0) <= SAME_WITHIN_M for a, b in pairs)
