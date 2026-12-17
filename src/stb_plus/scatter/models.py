"""Scatter models as Wavefront OBJ text: the scanned rocks and foliage cards a pack ships.

OBJ is plain text, diffable and opened by every 3D tool, so a reviewer can look at a
pack's meshes without this project. Positions are in metres in the kn5 frame (y up),
which is also OBJ's usual frame. UVs follow OBJ (v up, the image's bottom row at 0);
the reader turns them to the kn5's Direct3D convention (v down) and the writer back.
Only what the scatter needs is read: `v`, `vt`, `vn` and triangular `f` lines with all
three indices; anything else is ignored, and a malformed line is refused.
"""

from __future__ import annotations

import numpy as np

from stb_plus.scatter.shapes import Shape

FACE_CORNERS = 3
"""Corners per face: the scatter reads triangles only."""
INDEX_PARTS = 3
"""Parts of a face corner: position, UV and normal index."""


class ModelError(ValueError):
    """An OBJ model the scatter cannot read."""


def read_obj(text: str) -> Shape:
    """The shape in OBJ `text`, one vertex per distinct (position, UV, normal) value.

    Raises ModelError for a face that is not a triangle with all three indices, an
    index out of range, or a model with no faces.
    """
    # Step 1: the raw lists, by line keyword.
    lists: dict[str, list[list[str]]] = {"v": [], "vt": [], "vn": [], "f": []}
    for line in text.splitlines():
        parts = line.split()
        if parts and parts[0] in lists:
            lists[parts[0]].append(parts[1:])
    if not lists["f"]:
        raise ModelError("the model has no faces")
    # Step 2: each face corner's position, UV and normal; corners with equal values
    # become one vertex (a writer may list every corner on its own).
    corners = np.array([_corner(c) for face in lists["f"] for c in _triangle(face)])
    tables = (_floats(lists["v"], 3), _floats(lists["vt"], 2), _floats(lists["vn"], 3))
    for column, table in enumerate(tables):
        if corners[:, column].min() < 0 or corners[:, column].max() >= len(table):
            raise ModelError("a face index is out of range")
    values = np.concatenate([t[corners[:, c]] for c, t in enumerate(tables)], axis=1)
    unique, inverse = np.unique(values, axis=0, return_inverse=True)
    normals = unique[:, 5:8]
    length = np.linalg.norm(normals, axis=1, keepdims=True)
    return Shape(
        unique[:, 0:3],
        inverse.reshape(-1, FACE_CORNERS).astype(np.int64),
        unique[:, 3:5] * np.array([1.0, -1.0]) + np.array([0.0, 1.0]),
        normals / np.where(length > 0.0, length, 1.0),
    )


def write_obj(shape: Shape) -> str:
    """OBJ text of `shape` (normals required), UVs turned back to OBJ's v up."""
    if shape.normals is None:
        raise ModelError("write_obj needs the shape's normals")
    uvs = shape.uvs * np.array([1.0, -1.0]) + np.array([0.0, 1.0])
    lines = [f"v {x:.4f} {y:.4f} {z:.4f}" for x, y, z in shape.positions]
    lines += [f"vt {u:.5f} {v:.5f}" for u, v in uvs]
    lines += [f"vn {x:.3f} {y:.3f} {z:.3f}" for x, y, z in shape.normals]
    lines += ["f " + " ".join(f"{i + 1}/{i + 1}/{i + 1}" for i in tri) for tri in shape.triangles]
    return "\n".join(lines) + "\n"


def _triangle(face: list[str]) -> list[str]:
    """The three corners of a face line; ModelError unless it has exactly three."""
    if len(face) != FACE_CORNERS:
        raise ModelError(f"faces must be triangles, got {len(face)} corners")
    return face


def _corner(corner: str) -> tuple[int, int, int]:
    """Zero-based (position, uv, normal) indices of one `p/t/n` face corner."""
    parts = corner.split("/")
    if len(parts) != INDEX_PARTS or not all(parts):
        raise ModelError(f"face corner {corner!r} needs position, UV and normal indices")
    try:
        p, t, n = (int(part) - 1 for part in parts)
    except ValueError as error:
        raise ModelError(f"face corner {corner!r} is not three numbers") from error
    return p, t, n


def _floats(rows: list[list[str]], width: int) -> np.ndarray:
    """`rows` as a float array (n, width), keeping the first `width` values of each row."""
    try:
        return np.array(
            [[float(v) for v in row[:width]] for row in rows], dtype=np.float64
        ).reshape(-1, width)
    except ValueError as error:
        raise ModelError(f"a vertex line is not {width} numbers") from error
