"""Laying a recipe's pieces on its ground: one tileable mesh with a colour per corner.

Each kind of piece is drawn as a few shape variants, then scattered at random over
the tile (thinned into drifts where the recipe gathers them), sized, turned, tilted,
coloured and settled into the ground's relief. A piece near an edge is copied to the
far side too, so the baked tile wraps without a seam. The same seed lays the same tile.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.litter.ground import MARGIN_SHARE, Relief, sample_heights
from stb_plus.litter.recipe import LitterRecipe, Piece
from stb_plus.litter.shapes import piece_shape

VARIANTS = 8
"""Shape variants drawn per kind of piece."""
JITTER = (0.82, 1.15)
"""Range of a piece's brightness against its palette colour."""
MOTTLE = 0.12
"""Largest brightness change between one corner of a piece and another."""
DRIFT_WAVES = 4
"""Tileable waves summed into the drift field of a gathered kind."""
DRIFT_SCALE = (1, 4)
"""Range of a drift wave's repeats across the tile."""


@dataclass(frozen=True)
class LitterMesh:
    """Every piece of a layer as one mesh: corners (n, 3) m, triangles (m, 3), sRGB (n, 3)."""

    corners: np.ndarray
    faces: np.ndarray
    colours: np.ndarray


@dataclass(frozen=True)
class Placed:
    """Where each piece of one kind lies: plan points (k, 2), sizes, turns and variants."""

    xy: np.ndarray
    size: np.ndarray
    turn: np.ndarray
    variant: np.ndarray


def drift(xy: np.ndarray, tile_m: float, rng: np.random.Generator) -> np.ndarray:
    """A tileable 0..1 field at `xy` (k, 2): high where a gathered kind drifts together."""
    total = np.zeros(len(xy))
    for _ in range(DRIFT_WAVES):
        repeats = rng.integers(DRIFT_SCALE[0], DRIFT_SCALE[1] + 1, size=2)
        phase = rng.uniform(0.0, 2.0 * np.pi)
        total += np.cos(2.0 * np.pi * (xy / tile_m) @ repeats + phase)
    return np.asarray(0.5 + 0.5 * total / DRIFT_WAVES)


def placed(piece: Piece, tile_m: float, rng: np.random.Generator) -> Placed:
    """Where `piece`'s kind lies on a `tile_m` tile, its drifts thinned out."""
    count = int(rng.poisson(piece.per_m2 * tile_m * tile_m / max(1.0 - 0.5 * piece.patch, 0.1)))
    xy = rng.random((count, 2)) * tile_m
    # why: keeping a share that grows with the drift field gathers pieces into drifts.
    keep = rng.random(count) < (1.0 - piece.patch) + piece.patch * drift(xy, tile_m, rng) ** 2
    xy, kept = xy[keep], int(keep.sum())
    low, high = np.log(piece.size_m)
    size = np.exp(rng.uniform(low, high, kept))
    yaw = rng.uniform(0.0, 2.0 * np.pi, kept)
    lean, lean_dir = rng.uniform(0.0, piece.tilt, kept), rng.uniform(0.0, 2.0 * np.pi, kept)
    turn = np.stack([turn_matrix(*args) for args in zip(yaw, lean, lean_dir, strict=True)])
    return Placed(xy, size, turn.reshape(kept, 3, 3), rng.integers(0, VARIANTS, kept))


def turn_matrix(yaw: float, lean: float, lean_dir: float) -> np.ndarray:
    """A turn by `yaw` about z, then a lean of `lean` towards plan direction `lean_dir`."""
    cos, sin = np.cos(yaw), np.sin(yaw)
    spin = np.array([[cos, -sin, 0.0], [sin, cos, 0.0], [0.0, 0.0, 1.0]])
    axis = np.array([-np.sin(lean_dir), np.cos(lean_dir), 0.0])
    cross = np.array([[0.0, -axis[2], axis[1]], [axis[2], 0.0, -axis[0]], [-axis[1], axis[0], 0.0]])
    tilt = np.eye(3) + np.sin(lean) * cross + (1.0 - np.cos(lean)) * cross @ cross
    return np.asarray(tilt @ spin)


def wrapped(where: Placed, tile_m: float) -> Placed:
    """`where` plus a copy of each piece that reaches past an edge, on the far side."""
    reach = MARGIN_SHARE * tile_m + where.size / 2.0
    parts = []
    for dx in (-tile_m, 0.0, tile_m):
        for dy in (-tile_m, 0.0, tile_m):
            xy = where.xy + np.array([dx, dy])
            inside = np.all((xy > -reach[:, None]) & (xy < tile_m + reach[:, None]), axis=1)
            parts.append((xy[inside], inside))
    return Placed(
        np.concatenate([xy for xy, _ in parts]),
        np.concatenate([where.size[m] for _, m in parts]),
        np.concatenate([where.turn[m] for _, m in parts]),
        np.concatenate([where.variant[m] for _, m in parts]),
    )


def kind_mesh(piece: Piece, recipe: LitterRecipe, relief: Relief, seed: int) -> LitterMesh:
    """Every piece of one kind, settled on `relief`, as one coloured mesh."""
    rng = np.random.default_rng(seed)
    shapes = [piece_shape(piece.shape, piece.flat, rng) for _ in range(VARIANTS)]
    where = wrapped(placed(piece, recipe.tile_m, rng), recipe.tile_m)
    palette = np.array(piece.colours, dtype=np.float64)
    corners, faces, colours, start = [], [], [], 0
    for variant, (points, triangles) in enumerate(shapes):
        chosen = np.flatnonzero(where.variant == variant)
        if chosen.size == 0:
            continue
        # Step 1: size, turn and settle each piece: its foot sunk `sink` of its height.
        scaled = points[None, :, :] * where.size[chosen, None, None]
        turned = np.einsum("kij,knj->kni", where.turn[chosen], scaled)
        ground = sample_heights(relief, where.xy[chosen])
        sunk = ground - piece.sink * where.size[chosen] * points[:, 2].max()
        turned += np.concatenate([where.xy[chosen], sunk[:, None]], 1)[:, None, :]
        # Step 2: a palette colour per piece, jittered, mottled a little per corner.
        tone = palette[rng.integers(0, len(palette), chosen.size)] * rng.uniform(
            *JITTER, (chosen.size, 1)
        )
        mottle = 1.0 + rng.uniform(-MOTTLE, MOTTLE, (chosen.size, len(points), 1))
        corners.append(turned.reshape(-1, 3))
        colours.append((tone[:, None, :] * mottle).reshape(-1, 3))
        offsets = start + np.arange(chosen.size)[:, None, None] * len(points)
        faces.append((triangles[None, :, :] + offsets).reshape(-1, 3))
        start += chosen.size * len(points)
    return _joined(corners, faces, colours)


def _joined(
    corners: list[np.ndarray], faces: list[np.ndarray], colours: list[np.ndarray]
) -> LitterMesh:
    """One mesh from parts whose faces already count corners across the parts."""
    if not corners:
        return LitterMesh(np.zeros((0, 3)), np.zeros((0, 3), np.int64), np.zeros((0, 3), np.uint8))
    rgb = np.clip(np.rint(np.concatenate(colours)), 0, 255).astype(np.uint8)
    return LitterMesh(np.concatenate(corners), np.concatenate(faces), rgb)


def litter_mesh(recipe: LitterRecipe, relief: Relief) -> LitterMesh:
    """Every piece of `recipe`, each kind seeded apart, as one tileable coloured mesh."""
    meshes = [
        kind_mesh(p, recipe, relief, recipe.seed * 101 + i) for i, p in enumerate(recipe.pieces)
    ]
    offsets = np.cumsum([0] + [len(m.corners) for m in meshes])
    return _joined(
        [m.corners for m in meshes],
        [m.faces + offsets[i] for i, m in enumerate(meshes)],
        [m.colours.astype(np.float64) for m in meshes],
    )
