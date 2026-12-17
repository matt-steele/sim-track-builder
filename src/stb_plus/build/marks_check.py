"""Output check for the editor's marks: nothing the editor painted is lost (FR-22).

Every triangle of a MARKS mesh the export hid must end up somewhere: either over the
polished road, where the road's diffuse alpha must show paint, or in a kept
`polish_marks_<n>` copy. Hidden MARKS meshes must not draw. The check reads only the
written package (the road's own triangles, UVs and diffuse), not the code that
painted it.
"""

from __future__ import annotations

from collections import defaultdict

import numpy as np

from stb_plus.build.kn5_marks import MARKS_GROUP, ON_ROAD_RISE_M
from stb_plus.build.kn5_road import ROAD_GROUP
from stb_plus.core import Kn5, Node, TrackPackage, decode_dds

MIN_PAINTED_SHARE = 0.85
"""Share of the hidden marks over the road that must sit on paint (the rest: worn away)."""
CELL_M = 4.0
"""Side of the lookup grid over the road's triangles."""
KEPT_ROUNDING = 3
"""Decimals (millimetres) to which kept triangle middles are matched."""
UV = slice(6, 8)
"""Columns of a kn5 vertex holding its UV."""


class RoadUv:
    """The polished road's triangles, for "what atlas UV lies under (x, z)?"."""

    def __init__(self, chunks: list[Node]) -> None:
        """Indexes every triangle of the road `chunks` (identity group: local is world)."""
        corners, uvs = [], []
        for chunk in chunks:
            if chunk.mesh is None:
                continue
            triangles = chunk.mesh.indices.reshape(-1, 3)
            corners.append(chunk.mesh.positions[triangles].astype(np.float64))
            uvs.append(chunk.mesh.vertices[:, UV][triangles].astype(np.float64))
        self.corners = np.concatenate(corners)
        self.uvs = np.concatenate(uvs)
        self.cells: dict[tuple[int, int], list[int]] = defaultdict(list)
        low = np.floor(self.corners[:, :, [0, 2]].min(axis=1) / CELL_M).astype(int)
        high = np.floor(self.corners[:, :, [0, 2]].max(axis=1) / CELL_M).astype(int)
        for index, ((x0, z0), (x1, z1)) in enumerate(zip(low, high, strict=True)):
            for key in ((cx, cz) for cx in range(x0, x1 + 1) for cz in range(z0, z1 + 1)):
                self.cells[key].append(index)

    def uv(self, point: np.ndarray) -> np.ndarray | None:
        """The UV of the road under `point` within `ON_ROAD_RISE_M` of its height, or None."""
        key = (int(np.floor(point[0] / CELL_M)), int(np.floor(point[2] / CELL_M)))
        found = self.cells.get(key)
        if not found:
            return None
        # Barycentric weights of the point in each candidate triangle, in x-z.
        tri = self.corners[found]
        a, b, c = tri[:, 0], tri[:, 1], tri[:, 2]
        e1, e2, d = (b - a)[:, [0, 2]], (c - a)[:, [0, 2]], (point - a)[:, [0, 2]]
        det = e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]
        safe = np.where(np.abs(det) < 1e-12, 1.0, det)
        v = (d[:, 0] * e2[:, 1] - d[:, 1] * e2[:, 0]) / safe
        w = (e1[:, 0] * d[:, 1] - e1[:, 1] * d[:, 0]) / safe
        weights = np.stack([1.0 - v - w, v, w], axis=1)
        height = np.sum(weights * tri[:, :, 1], axis=1)
        hits = np.flatnonzero(
            (np.abs(det) >= 1e-12)
            & (weights.min(axis=1) >= -1e-9)
            & (np.abs(height - point[1]) <= ON_ROAD_RISE_M)
        )
        if not len(hits):
            return None
        first = hits[0]
        return np.asarray(weights[first] @ self.uvs[found][first])


def marks_problems(before: TrackPackage, after: TrackPackage, hidden: frozenset[str]) -> list[str]:
    """Problems with the editor's hidden MARKS meshes in `after` (see the module note)."""
    # Step 1: the hidden marks as the editor wrote them, and that they no longer draw.
    marks = {n.name: n for m in before.models for n, _ in m.kn5.root.walk() if n.name in hidden}
    marks = {name: node for name, node in marks.items() if node.name.startswith("MARKS")}
    if not marks:
        return []
    problems = [
        f"marks mesh {n.name} is hidden but still drawn"
        for m in after.models
        for n, _ in m.kn5.root.walk()
        if n.name in marks and n.mesh is not None and (n.mesh.visible or n.mesh.renderable)
    ]
    # Step 2: every triangle is kept, or lies on the road over paint.
    road, alpha = road_paint(after)
    kept = kept_middles(after)
    lost, over, painted = 0, 0, 0
    for node in marks.values():
        assert node.mesh is not None  # why: only mesh nodes carry MARKS names here
        middles = node.mesh.positions[node.mesh.indices.reshape(-1, 3)].mean(axis=1)
        for middle in middles.astype(np.float64):
            uv = road.uv(middle) if road is not None else None
            if uv is not None:
                over += 1
                painted += int(paint_at(alpha, uv) > 0)
            elif tuple(np.round(middle, KEPT_ROUNDING)) not in kept:
                lost += 1
    problems += [f"{lost} hidden marks triangles are neither on the road nor kept"] if lost else []
    if over and painted < MIN_PAINTED_SHARE * over:
        problems.append(f"only {painted} of {over} hidden marks triangles on the road are painted")
    return problems


def road_paint(after: TrackPackage) -> tuple[RoadUv | None, np.ndarray]:
    """The road's triangle lookup and its diffuse alpha (rows, cols), first row v = 0."""
    for model in after.models:
        chunks = [n for g in model.kn5.root.children if g.name == ROAD_GROUP for n in g.children]
        if chunks:
            return RoadUv(chunks), diffuse_alpha(model.kn5, chunks)
    return None, np.zeros((1, 1), dtype=np.uint8)


def diffuse_alpha(kn5: Kn5, chunks: list[Node]) -> np.ndarray:
    """The alpha of the road material's `txDiffuse`, top mip (zeros if it has none)."""
    meshes = [c.mesh for c in chunks if c.mesh is not None]
    name = kn5.materials[meshes[0].material_id].samplers.get("txDiffuse")
    data = {t.name: t.data for t in kn5.textures}.get(name or "")
    if data is None:
        return np.zeros((1, 1), dtype=np.uint8)
    top = decode_dds(data)[0]
    return np.asarray(top[:, :, 3]) if top.shape[2] == 4 else np.zeros((1, 1), dtype=np.uint8)


def paint_at(alpha: np.ndarray, uv: np.ndarray) -> int:
    """The alpha texel under `uv` (nearest, clamped)."""
    rows, cols = alpha.shape
    col = min(max(int(uv[0] * cols), 0), cols - 1)
    row = min(max(int(uv[1] * rows), 0), rows - 1)
    return int(alpha[row, col])


def kept_middles(after: TrackPackage) -> set[tuple[float, ...]]:
    """Triangle middles (rounded to `KEPT_ROUNDING`) of every kept marks mesh in `after`."""
    found: set[tuple[float, ...]] = set()
    for model in after.models:
        for group in model.kn5.root.children:
            if group.name != MARKS_GROUP:
                continue
            for node in group.children:
                if node.mesh is None:
                    continue
                middles = node.mesh.positions[node.mesh.indices.reshape(-1, 3)].mean(axis=1)
                found |= {tuple(np.round(m, KEPT_ROUNDING)) for m in middles.astype(np.float64)}
    return found
