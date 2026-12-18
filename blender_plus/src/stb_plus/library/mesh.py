"""Prop meshes for the library's own-work models, and the primitives they are built from.

Every mesh is in the kn5 frame (Y up, metres, x east, z south) with the model's
origin on the ground at its foot. A triangle (a, b, c) faces the way `(b - a) x
(c - a)` points, as the build's barrier parts do, and every vertex carries that
face's normal, so edges stay sharp. UVs are in metres for tiled materials (a stage
divides by the material's `tileM`) and 0 to 1 across a panel for signs.
"""

from __future__ import annotations

import itertools
from collections.abc import Sequence
from dataclasses import dataclass, field

import numpy as np

UV_METRES = "metres"
"""UVs measured in metres, for tiled materials."""
UV_PANEL = "panel"
"""UVs from 0 to 1 across a panel, for signs and other single images."""
FRONT_FACE = 3
"""Index of a box's face towards -z, where signs face."""
UP = np.array([0.0, 1.0, 0.0])
"""The kn5 frame's up direction."""


@dataclass(frozen=True)
class PropMesh:
    """One material's share of a model: positions, normals, UVs (n, ...) and triangles (k, 3)."""

    material: str
    uv_space: str
    positions: np.ndarray = field(repr=False)
    normals: np.ndarray = field(repr=False)
    uvs: np.ndarray = field(repr=False)
    triangles: np.ndarray = field(repr=False)

    @property
    def triangle_count(self) -> int:
        """Number of triangles."""
        return len(self.triangles)


def quad(
    corners: np.ndarray, uv_size: tuple[float, float], material: str, uv_space: str
) -> PropMesh:
    """A flat quad from four corners (4, 3) in order round its front, UVs 0..`uv_size`.

    The first corner is the bottom left seen from the front; the quad faces the way
    the corners turn anticlockwise from there.
    """
    # Step 1: the face normal from the first three corners.
    corners = np.asarray(corners, dtype=np.float64)
    normal = np.cross(corners[1] - corners[0], corners[2] - corners[0])
    normal /= np.linalg.norm(normal)
    # Step 2: UVs with v growing downwards, as DDS rows do.
    width, height = uv_size
    uvs = np.array([[0.0, height], [width, height], [width, 0.0], [0.0, 0.0]])
    triangles = np.array([[0, 1, 2], [0, 2, 3]])
    return PropMesh(material, uv_space, corners, np.tile(normal, (4, 1)), uvs, triangles)


def box(
    size: Sequence[float], centre: Sequence[float], material: str, omit: Sequence[int] = ()
) -> list[PropMesh]:
    """Outward quads of a box `size` (x, y, z) metres round `centre`, UVs in metres.

    `omit` lists face indices to leave out (`FRONT_FACE`), for a face a sign replaces.
    """
    sx, sy, sz = (float(v) / 2.0 for v in size)
    c = np.asarray(centre, dtype=np.float64)
    # Step 1: each face as (normal axis sign, its two in-face half-extent vectors).
    x, y, z = np.eye(3)
    faces = [
        (x * sx, -z * sz, y * sy), (-x * sx, z * sz, y * sy),
        (z * sz, x * sx, y * sy), (-z * sz, -x * sx, y * sy),
        (y * sy, x * sx, -z * sz), (-y * sy, x * sx, z * sz),
    ]  # fmt: skip
    # Step 2: corners bottom left, bottom right, top right, top left as seen from outside.
    meshes = []
    for index, (out, right, up) in enumerate(faces):
        if index in omit:
            continue
        corners = c + out + np.array([-right - up, right - up, right + up, -right + up])
        size_uv = (2.0 * float(np.linalg.norm(right)), 2.0 * float(np.linalg.norm(up)))
        meshes.append(quad(corners, size_uv, material, UV_METRES))
    return meshes


@dataclass(frozen=True)
class Upright:
    """How a prism stands: bottom and top heights (y), top ring scale, and smooth sides.

    `taper` scales the top ring about its centre (1 is a straight prism, below 1 a
    frustum). `smooth` points the side normals straight out from the centre (round
    posts); it only applies when `taper` is 1, otherwise each face stays flat.
    """

    bottom: float
    top: float
    taper: float = 1.0
    smooth: bool = False


def prism(ring: np.ndarray, stand: Upright, material: str) -> list[PropMesh]:
    """An upright prism or frustum over a closed convex ring (n, 2) of (x, z) points.

    Sides get UVs in metres (round the ring, up the side); the top is capped and the
    bottom left open, as every prop stands on something.
    """
    # Step 1: one quad per side, wound to face away from the centre.
    bottom, top = stand.bottom, stand.top
    ring = np.asarray(ring, dtype=np.float64)
    meshes = []
    run = 0.0
    centre = ring.mean(axis=0)
    upper = centre + (ring - centre) * stand.taper
    for k, (a, b) in enumerate(zip(ring, np.roll(ring, -1, axis=0), strict=True)):
        ta, tb = upper[k], upper[(k + 1) % len(ring)]
        corners = np.array(
            [[a[0], bottom, a[1]], [b[0], bottom, b[1]], [tb[0], top, tb[1]], [ta[0], top, ta[1]]]
        )
        width = float(np.linalg.norm(b - a))
        side = quad(corners, (width, top - bottom), material, UV_METRES)
        if np.dot(side.normals[0, [0, 2]], (a + b) / 2.0 - centre) < 0:
            side = quad(corners[[1, 0, 3, 2]], (width, top - bottom), material, UV_METRES)
        side.uvs[:, 0] += run
        run += width
        if stand.smooth and stand.taper == 1.0:
            spokes = np.c_[
                side.positions[:, 0] - centre[0], np.zeros(4), side.positions[:, 2] - centre[1]
            ]
            side.normals[:] = spokes / np.linalg.norm(spokes, axis=1, keepdims=True)
        meshes.append(side)
    # Step 2: the cap, a fan from the centre.
    meshes.append(cap(upper, top, material))
    return meshes


def cap(ring: np.ndarray, height: float, material: str) -> PropMesh:
    """A flat, upward-facing fan over a convex ring (n, 2) of (x, z) points at `height`."""
    centre = ring.mean(axis=0)
    points = np.vstack([centre, ring])
    positions = np.c_[points[:, 0], np.full(len(points), height), points[:, 1]]
    n = len(ring)
    i = np.arange(n)
    triangles = np.c_[np.zeros(n, dtype=int), i + 1, (i + 1) % n + 1]
    return PropMesh(
        material, UV_METRES, positions, np.tile(UP, (n + 1, 1)), points.copy(), triangles
    )


def circle(radius: float, sides: int, centre: Sequence[float] = (0.0, 0.0)) -> np.ndarray:
    """A ring (sides, 2) of (x, z) points round `centre`, anticlockwise seen from above."""
    angles = np.linspace(0.0, 2.0 * np.pi, sides, endpoint=False)
    # why: with x east and z south, anticlockwise from above runs from +x towards -z.
    ring: np.ndarray = np.c_[np.cos(angles), -np.sin(angles)] * radius
    placed: np.ndarray = ring + np.asarray(centre, dtype=np.float64)
    return placed


def moved(
    meshes: Sequence[PropMesh], offset: Sequence[float], turn_rad: float = 0.0
) -> list[PropMesh]:
    """`meshes` turned `turn_rad` about the up axis (anticlockwise from above), then moved."""
    cos, sin = np.cos(turn_rad), np.sin(turn_rad)
    # why: anticlockwise from above maps +x towards -z in a frame with z south.
    rotation = np.array([[cos, 0.0, -sin], [0.0, 1.0, 0.0], [sin, 0.0, cos]])
    shift = np.asarray(offset, dtype=np.float64)
    return [
        PropMesh(
            m.material,
            m.uv_space,
            m.positions @ rotation + shift,
            m.normals @ rotation,
            m.uvs,
            m.triangles,
        )
        for m in meshes
    ]


def merged(meshes: Sequence[PropMesh]) -> list[PropMesh]:
    """One mesh per (material, UV space), in first-seen order, joining `meshes`."""
    groups: dict[tuple[str, str], list[PropMesh]] = {}
    for mesh in meshes:
        groups.setdefault((mesh.material, mesh.uv_space), []).append(mesh)
    out = []
    for (material, uv_space), parts in groups.items():
        # Step 1: offset each part's triangles by the vertices before it.
        starts = np.cumsum([0] + [len(p.positions) for p in parts[:-1]])
        triangles = np.vstack([p.triangles + s for p, s in zip(parts, starts, strict=True)])
        out.append(
            PropMesh(
                material, uv_space,
                np.vstack([p.positions for p in parts]).astype(np.float32),
                np.vstack([p.normals for p in parts]).astype(np.float32),
                np.vstack([p.uvs for p in parts]).astype(np.float32),
                triangles.astype(np.int32),
            )
        )  # fmt: skip
    return out


def sign_quad(
    size: tuple[float, float], centre: tuple[float, float, float], material: str
) -> PropMesh:
    """A sign quad `size` (width, height) round `centre`, facing -z, UVs 0..1 across it."""
    width, height = size
    x, y, z = centre
    corners = np.array(
        [[x + width / 2, y - height / 2, z], [x - width / 2, y - height / 2, z],
         [x - width / 2, y + height / 2, z], [x + width / 2, y + height / 2, z]]
    )  # fmt: skip
    return quad(corners, (1.0, 1.0), material, UV_PANEL)


def front_around(
    face: tuple[tuple[float, float], tuple[float, float], float],
    holes: Sequence[tuple[tuple[float, float], tuple[float, float]]],
    material: str,
) -> list[PropMesh]:
    """A front (-z) face with rectangular holes cut out, for signs to fill, so none overlap.

    `face` is ((x0, x1), (y0, y1), z); each hole is ((x0, x1), (y0, y1)). The face is
    cut along every hole edge and the cells outside all holes become quads. A sign
    drawn over a host face would flicker with it at distance (equal depths).
    """
    (fx, fy, z) = face
    # Step 1: grid lines from the face edges and every hole edge, inside the face.
    xs = sorted({*fx, *(v for h in holes for v in h[0] if fx[0] < v < fx[1])})
    ys = sorted({*fy, *(v for h in holes for v in h[1] if fy[0] < v < fy[1])})
    cells = []
    # Step 2: keep each cell whose centre is outside every hole.
    for x0, x1 in itertools.pairwise(xs):
        for y0, y1 in itertools.pairwise(ys):
            mx, my = (x0 + x1) / 2.0, (y0 + y1) / 2.0
            if any(h[0][0] < mx < h[0][1] and h[1][0] < my < h[1][1] for h in holes):
                continue
            corners = np.array([[x1, y0, z], [x0, y0, z], [x0, y1, z], [x1, y1, z]])
            cells.append(quad(corners, (x1 - x0, y1 - y0), material, UV_METRES))
    return cells
