"""Checks on the written package, read back from disk (FR-22).

Each check tests a consequence, not the code that produced it: physics meshes keep
every byte but the two render flags, hidden editor trees no longer draw, nothing
else in the editor's kn5 changed, the hidden road is covered by the polished road,
every mesh fits AC1's limits, the hidden kerbs and walls are covered by the new
edges (`edge_check`), the hidden run-off is drawn by its copies (`runoff_check`),
the editor's hidden marks are painted on the road or kept (`marks_check`), the
polished road is graphics only, the road and the edges draw with stock shaders
whose textures are all embedded and readable, every other file is copied
unchanged, the files the export adds (pack licences) are there as written, and
nothing breaks a confirmed capability of a loader profile (`stb_plus.compat`).
"""

from __future__ import annotations

import hashlib
from collections import Counter

import numpy as np

from stb_plus.build.edge_check import edge_problems
from stb_plus.build.edges import EDGE_SURFACES
from stb_plus.build.editor_trees import hidden_drawn_problems
from stb_plus.build.kn5_edges import EDGE_GROUP
from stb_plus.build.kn5_road import ROAD_GROUP
from stb_plus.build.kn5_runoff import RUNOFF_GROUP
from stb_plus.build.marks_check import marks_problems
from stb_plus.build.physics import (
    PhysicsMesh,
    passthrough_problems,
    physics_manifest,
    physics_meshes,
)
from stb_plus.build.road_look import STOCK_SHADERS
from stb_plus.build.runoff_check import runoff_problems
from stb_plus.compat import profile_problems
from stb_plus.core import (
    BUILTIN_SURFACES,
    MAX_MESH_VERTICES,
    FormatError,
    Kn5,
    Node,
    SurfaceIndex,
    TrackPackage,
    check_dds,
    classify_mesh,
    triangles_of,
)
from stb_plus.runoff import LANE, style_for


def output_problems(  # noqa: PLR0913 - the source, output and three exemptions
    before: TrackPackage,
    after: TrackPackage,
    replaced: frozenset[str],
    added: dict[str, bytes],
    *,
    overridden: frozenset[str] = frozenset(),
) -> list[str]:
    """Every problem found comparing the written package `after` with the source `before`.

    `replaced` names the physics meshes the export hid under the polished road;
    `added` holds the files the export adds (path and bytes), such as pack licences.
    `overridden` names the graphics nodes a hand edit deliberately replaced; they may differ.
    """
    # Step 1: physics passthrough (render flags masked) and the flags themselves.
    meshes = physics_meshes(after)
    problems = passthrough_problems(
        physics_manifest(physics_meshes(before)), physics_manifest(meshes)
    )
    problems += flag_problems(meshes, replaced)
    nodes = [node for model in after.models for node, _ in model.kn5.root.walk()]
    problems += hidden_drawn_problems(nodes, replaced)
    # Step 2: everything else in the kn5 files, the new road, and the other files.
    problems += unchanged_node_problems(before, after, replaced, overridden=overridden)
    hidden = [m for m in meshes if m.node.name in replaced]
    runoff = [m for m in hidden if style_for(m.surface) is not None]
    road = [m for m in hidden if m.surface not in EDGE_SURFACES and style_for(m.surface) is None]
    problems += road_problems(after, road)
    problems += edge_problems(after, [m for m in hidden if m.surface in EDGE_SURFACES])
    problems += runoff_problems(after, runoff, material_problems)
    problems += edge_texture_problems(after)
    problems += marks_problems(before, after, replaced)
    problems += file_problems(before, after, added)
    # Step 3: what every loader profile confirms it reads (FR-14).
    problems += profile_problems(after)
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
    before: TrackPackage,
    after: TrackPackage,
    replaced: frozenset[str],
    overridden: frozenset[str] = frozenset(),
) -> list[str]:
    """Nodes of the source (other than replaced or overridden meshes) missing or changed.

    An overridden node is a hand edit's replacement mesh, so it is expected to differ.
    Physics meshes are never exempt: they are refused as overrides and checked by passthrough.

    Nodes are compared as (name, SHA-256 of the record) counts, so duplicate names
    (marker meshes under their dummies) are counted rather than collapsed.
    """
    skipped = replaced | overridden
    old, new = _record_counts(before, skipped), _record_counts(after, skipped)
    missing = old - new
    return [f"node {name} changed or missing" for name, _ in sorted(missing)]


def road_problems(after: TrackPackage, hidden: list[PhysicsMesh]) -> list[str]:
    """Problems with the polished road: absent, too big, physical, or leaving gaps.

    A gap is a triangle of a hidden physics mesh that no road chunk or lane copy covers.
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
    kn5 = next(
        m.kn5 for m in after.models if any(g.name == ROAD_GROUP for g in m.kn5.root.children)
    )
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
    # Step 3: materials, and every hidden road triangle under the road or a lane copy.
    lanes = [(model.kn5, lane_copies(model.kn5)) for model in after.models]
    problems += [
        p for lane_kn5, nodes in lanes if nodes for p in material_problems(lane_kn5, nodes, "lane")
    ]
    cover = chunks + [node for _, nodes in lanes for node in nodes]
    return problems + material_problems(kn5, chunks) + coverage_problems(cover, hidden)


def lane_copies(kn5: Kn5) -> list[Node]:
    """The copies in `kn5` drawing the road the lap road leaves (pit lane, joining roads)."""
    return [
        node
        for group in kn5.root.children
        if group.name == RUNOFF_GROUP
        for node in group.children
        if node.name.startswith(LANE.prefix)
    ]


def material_problems(kn5: Kn5, chunks: list[Node], label: str = "road") -> list[str]:
    """Meshes whose material is not a stock shader, or names a missing or unreadable texture.

    FR-13: the base package uses stock AC1 shaders only, and every texture a sampler
    of the polished road or edges names must be embedded in the same kn5 and decode
    as DDS. `label` names the meshes' kind in each problem.
    """
    textures = {t.name: t.data for t in kn5.textures}
    problems = []
    for material_id in sorted({c.mesh.material_id for c in chunks if c.mesh is not None}):
        material = kn5.materials[material_id]
        if material.shader not in STOCK_SHADERS:
            problems.append(f"{label} material {material.name} uses {material.shader}, not stock")
        for sampler, name in material.samplers.items():
            try:
                check_dds(textures[name])
            except KeyError:
                problems.append(
                    f"{label} material {material.name}: {sampler} texture {name} missing"
                )
            except FormatError as error:
                problems.append(f"{label} material {material.name}: {name} unreadable ({error})")
    return problems


def edge_texture_problems(after: TrackPackage) -> list[str]:
    """Edge meshes in `after` whose material's textures are missing or unreadable."""
    problems = []
    for model in after.models:
        nodes = [n for g in model.kn5.root.children if g.name == EDGE_GROUP for n in g.children]
        problems += material_problems(model.kn5, nodes, "edge") if nodes else []
    return problems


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
        uncovered = int((~road.hits(centres[:, 0], centres[:, 2]).found).sum())
        if uncovered:
            problems.append(
                f"physics mesh {mesh.node.name}: {uncovered} hidden triangles uncovered"
            )
    return problems


def file_problems(before: TrackPackage, after: TrackPackage, added: dict[str, bytes]) -> list[str]:
    """Source files missing from the output, changed (other than kn5 models), or new.

    The `added` files (path and bytes) are expected in the output, exactly as given.
    """
    models = {model.file for model in before.models}
    old = {f.path: f.sha256 for f in before.files}
    old |= {path: hashlib.sha256(data).hexdigest() for path, data in added.items()}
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
