"""Checks on the written package, read back from disk (FR-22).

Each check tests a consequence, not the code that produced it: physics meshes keep
every byte but the two render flags, nothing else in the editor's kn5 changed, the
hidden road is covered by the polished road, every mesh fits AC1's limits, the
polished road is graphics only, and every other file is copied unchanged.
"""

from __future__ import annotations

import hashlib
from collections import Counter

import numpy as np

from stb_plus.build.kn5_road import ROAD_GROUP
from stb_plus.build.physics import (
    PhysicsMesh,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
)
from stb_plus.core import (
    BUILTIN_SURFACES,
    MAX_MESH_VERTICES,
    Node,
    SurfaceIndex,
    TrackPackage,
    classify_mesh,
    triangles_of,
)


def output_problems(
    before: TrackPackage, after: TrackPackage, replaced: frozenset[str]
) -> list[str]:
    """Every problem found comparing the written package `after` with the source `before`.

    `replaced` names the physics meshes the export hid under the polished road.
    """
    # Step 1: physics passthrough (render flags masked) and the flags themselves.
    meshes = physics_meshes(after)
    problems = passthrough_problems(
        physics_manifest(physics_meshes(before)), physics_manifest(meshes)
    )
    problems += flag_problems(meshes, replaced)
    # Step 2: everything else in the kn5 files, the new road, and the other files.
    problems += unchanged_node_problems(before, after, replaced)
    problems += road_problems(after, [m for m in meshes if m.node.name in replaced])
    problems += file_problems(before, after)
    return problems


def flag_problems(meshes: list[PhysicsMesh], replaced: frozenset[str]) -> list[str]:
    """Replaced physics meshes that still draw."""
    return [
        f"physics mesh {m.node.name} is replaced but still drawn"
        for m in meshes
        if m.node.name in replaced
        and m.node.mesh is not None
        and (m.node.mesh.visible or m.node.mesh.renderable)
    ]


def unchanged_node_problems(
    before: TrackPackage, after: TrackPackage, replaced: frozenset[str]
) -> list[str]:
    """Nodes of the source (other than replaced meshes) missing from the output or changed.

    Nodes are compared as (name, SHA-256 of the record) counts, so duplicate names
    (marker meshes under their dummies) are counted rather than collapsed.
    """
    old, new = _record_counts(before, replaced), _record_counts(after, replaced)
    missing = old - new
    return [f"node {name} changed or missing" for name, _ in sorted(missing)]


def road_problems(after: TrackPackage, hidden: list[PhysicsMesh]) -> list[str]:
    """Problems with the polished road: absent, too big, physical, or leaving gaps.

    A gap is a triangle of a hidden physics mesh that no road chunk covers.
    """
    # Step 1: find the road group in the output.
    chunks = [
        node
        for model in after.models
        for group in model.kn5.root.children
        if group.name == ROAD_GROUP
        for node in group.children
    ]
    if not chunks:
        return [f"no {ROAD_GROUP} group in the output"]
    # Step 2: each chunk fits the limit and is graphics only by the naming rules.
    keys = _surface_keys(after)
    problems = [
        f"road chunk {c.name} has {len(c.mesh.vertices)} vertices"
        for c in chunks
        if c.mesh is not None and len(c.mesh.vertices) > MAX_MESH_VERTICES
    ]
    problems += [
        f"road chunk {c.name} would be physical"
        for c in chunks
        if classify_mesh(c.name, keys).role == "physics"
    ]
    return problems + coverage_problems(chunks, hidden)


def coverage_problems(chunks: list[Node], hidden: list[PhysicsMesh]) -> list[str]:
    """Hidden physics meshes with a triangle that the polished road does not cover.

    Tested at each hidden triangle's centre, in x-z, against the road's triangles
    (the chunks sit under an identity dummy at the root, so local is world).
    """
    parts = [
        triangles_of(c.mesh.positions.astype(np.float64), c.mesh.indices)
        for c in chunks
        if c.mesh is not None
    ]
    road = SurfaceIndex(np.concatenate(parts))
    problems = []
    for mesh in hidden:
        assert mesh.node.mesh is not None  # why: physics meshes are mesh nodes
        centres = triangles_of(mesh.world_positions(), mesh.node.mesh.indices).mean(axis=1)
        uncovered = sum(road.hit(x, z) is None for x, _, z in centres)
        if uncovered:
            problems.append(
                f"physics mesh {mesh.node.name}: {uncovered} hidden triangles uncovered"
            )
    return problems


def file_problems(before: TrackPackage, after: TrackPackage) -> list[str]:
    """Source files missing from the output, changed (other than kn5 models), or new."""
    models = {model.file for model in before.models}
    old = {f.path: f.sha256 for f in before.files}
    new = {f.path: f.sha256 for f in after.files}
    problems = [f"file {p} missing" for p in sorted(old.keys() - new.keys())]
    problems += [f"unexpected file {p}" for p in sorted(new.keys() - old.keys())]
    problems += [
        f"file {p} changed"
        for p in sorted(old.keys() & new.keys())
        if p not in models and old[p] != new[p]
    ]
    return problems


def _record_counts(package: TrackPackage, replaced: frozenset[str]) -> Counter[tuple[str, str]]:
    """(name, record SHA-256) counts of every node outside the road group, minus replaced."""
    counts: Counter[tuple[str, str]] = Counter()
    for model in package.models:
        for top in model.kn5.root.children:
            if top.name == ROAD_GROUP:
                continue
            for node, _ in top.walk():
                if node.name not in replaced:
                    counts[(node.name, hashlib.sha256(node.raw).hexdigest())] += 1
    return counts


def _surface_keys(package: TrackPackage) -> tuple[str, ...]:
    """The package's surface keys plus AC's built-in ones."""
    return tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values) + BUILTIN_SURFACES
