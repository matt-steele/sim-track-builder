"""The editor's painted marks against the polished road: hide what the road now paints.

The editor draws its lines as flat strips (visual `MARKS<n>` meshes) a few millimetres
over the road. The polished road paints its own, worn lines (`markings`,
`wear_lines`), so a strip left over the road would hide them. Each MARKS mesh with
triangles on the road is hidden by its render flags, as covered physics meshes are,
and its triangles off the road (the pit lane's marks, on the editor's pit surface)
carry on in a copy named `polish_marks_<n>` with the same material, in a
`polish_marks` group beside the original. A MARKS mesh with nothing on the road is
left as it is.
"""

from __future__ import annotations

from dataclasses import dataclass, replace

import numpy as np

from stb_plus.build.kn5_export import PolishedModel, hide_meshes
from stb_plus.build.kn5_road import bounding_sphere
from stb_plus.build.markings import RoadFrame, road_frame
from stb_plus.build.road import RoadGrid
from stb_plus.core import BUILTIN_SURFACES, NODE_DUMMY, NODE_MESH, Node, TrackPackage, classify_mesh

MARKS_WORD = "MARKS"
"""Start of the editor's painted mark mesh names."""
MARKS_GROUP = "polish_marks"
"""Dummy holding the kept off-road marks. No leading digits: graphics only."""
KEPT_PREFIX = "polish_marks_"
"""Start of each kept mesh's name, followed by the original's number."""
ON_ROAD_SLACK_M = 0.05
"""A mark triangle is on the road when its middle is within this of the road's width..."""
ON_ROAD_RISE_M = 0.3
"""...and this close to the road's height (a bridge over the road is not on it)."""


@dataclass(frozen=True)
class KeptMarks:
    """The off-road remainder of one hidden MARKS mesh: its model file and its node."""

    file: str
    node: Node


@dataclass(frozen=True)
class MarksSplit:
    """The MARKS meshes hidden under the painted road, and their kept off-road parts."""

    hidden: tuple[str, ...]
    kept: tuple[KeptMarks, ...]


def is_marks(name: str, keys: tuple[str, ...]) -> bool:
    """Whether a mesh name is one of the editor's visual painted marks."""
    return name.startswith(MARKS_WORD) and classify_mesh(name, keys).role == "visual"


def on_road(frame: RoadFrame, points: np.ndarray) -> np.ndarray:
    """Which of `points` (n, 3) lie on the road surface of `frame`."""
    s, x, rise = frame.places(points)
    width = np.interp(s, frame.s, frame.width)
    across = (x >= -ON_ROAD_SLACK_M) & (x <= width + ON_ROAD_SLACK_M)
    inside = (s >= frame.s[0] - ON_ROAD_SLACK_M) & (s <= frame.s[-1] + ON_ROAD_SLACK_M)
    return np.asarray(across & inside & (np.abs(rise) <= ON_ROAD_RISE_M))


def marks_split(package: TrackPackage, grid: RoadGrid) -> MarksSplit:
    """The MARKS meshes of `package` that the conformed road `grid` paints over."""
    keys = tuple(s.values["KEY"] for s in package.surfaces if "KEY" in s.values)
    keys += BUILTIN_SURFACES
    frame = road_frame(grid)
    hidden: list[str] = []
    kept: list[KeptMarks] = []
    for model in package.models:
        for node, world in model.kn5.root.walk():
            # why: kept copies go under an identity group, so only unplaced marks split.
            if node.mesh is None or not is_marks(node.name, keys):
                continue
            if not np.allclose(world, np.identity(4)):
                continue
            triangles = node.mesh.indices.reshape(-1, 3)
            middles = node.mesh.positions[triangles].mean(axis=1).astype(np.float64)
            road = on_road(frame, middles)
            if not road.any():
                continue
            hidden.append(node.name)
            if not road.all():
                kept.append(KeptMarks(model.file, kept_node(node, triangles[~road])))
    return MarksSplit(tuple(hidden), tuple(kept))


def kept_node(node: Node, triangles: np.ndarray) -> Node:
    """A copy of the mesh `node` holding only `triangles` (m, 3), renamed `polish_marks_<n>`.

    Raises ValueError when `node` holds no mesh.
    """
    if node.mesh is None:
        raise ValueError(f"{node.name} is not a mesh")
    used, inverse = np.unique(triangles.ravel(), return_inverse=True)
    vertices = node.mesh.vertices[used]
    indices = inverse.astype(node.mesh.indices.dtype)
    mesh = replace(
        node.mesh,
        vertices=vertices,
        indices=indices,
        sphere=bounding_sphere(vertices[:, 0:3].astype(np.float64)),
        visible=True,
        renderable=True,
    )
    name = KEPT_PREFIX + node.name[len(MARKS_WORD) :]
    return Node(NODE_MESH, name, True, mesh=mesh)


def with_marks(models: list[PolishedModel], split: MarksSplit | None) -> list[PolishedModel]:
    """`models` with the split's MARKS meshes hidden and their kept parts in `polish_marks`."""
    if split is None or not split.hidden:
        return models
    names = frozenset(split.hidden)
    out = []
    for model in models:
        root = hide_meshes(model.kn5.root, names)
        kept = tuple(k.node for k in split.kept if k.file == model.file)
        if kept:
            group = Node(NODE_DUMMY, MARKS_GROUP, True, matrix=np.identity(4), children=kept)
            root = replace(root, children=(*root.children, group))
        out.append(replace(model, kn5=replace(model.kn5, root=root)))
    return out
