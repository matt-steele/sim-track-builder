"""Test-only builders for terrain: square ground sheets and small artefacts."""

from __future__ import annotations

import numpy as np

from stb_plus.ingest import GeoFrame, Grid, SourceInfo, TerrainArtefact


def sheet(bounds: tuple[float, float, float, float], n: int, height: float = 0.0):
    """A flat ground sheet over (x0, x1, z0, z1): n x n quads, triangles facing up."""
    x0, x1, z0, z1 = bounds
    xs, zs = np.linspace(x0, x1, n + 1), np.linspace(z0, z1, n + 1)
    gx, gz = np.meshgrid(xs, zs)
    positions = np.c_[gx.ravel(), np.full(gx.size, height), gz.ravel()]
    triangles = []
    for r in range(n):
        for c in range(n):
            a, b = r * (n + 1) + c, r * (n + 1) + c + 1
            d, e = a + n + 1, b + n + 1
            # (x right, z down the rows): a b / d e; up-facing is a, d, b then b, d, e.
            triangles += [(a, d, b), (b, d, e)]
    return positions, np.array(triangles)


def artefact(origin=(-200.0, -200.0), spacing=10.0, shape=(41, 41), height=500.0):
    """An artefact of constant height over a grid, all bare ground (class 60)."""
    rows, cols = shape
    grid = Grid(origin, spacing, cols, rows)
    heights = np.full(shape, height, dtype=np.float32)
    cover = np.full(shape, 60, dtype=np.uint8)
    source = SourceInfo("test", "Test", "CC0-1.0", "test")
    return TerrainArtefact("hash", GeoFrame(0.0, 0.0, 0.0), grid, heights, cover, {}, (source,))
