"""A small synthetic scatter site for the scatter tests (FR-8).

Ground: a level 200 m square (with a 45-degree bank in one corner). Keep-out: a
10 m road along x at z = 0 and a run-off patch beside it. A wall runs along
z = 40. Road edges are at z = -5 and z = +5, with s = x + 100.
"""

import numpy as np

from stb_plus.scatter import GroundProbe, ScatterRule, ScatterSettings, Site


def flat(x, z):
    """Level ground at y = 0."""
    return 0.0 * x


def grid_triangles(xs, zs, step, height=flat):
    """Triangles (n, 3, 3) covering the x range `xs` by the z range `zs` in `step` squares."""
    (x0, x1), (z0, z1) = xs, zs
    tris = []
    for x in np.arange(x0, x1, step):
        for z in np.arange(z0, z1, step):
            a, b = (x, z), (x + step, z)
            c, d = (x + step, z + step), (x, z + step)
            for tri in ((a, b, c), (a, c, d)):
                tris.append([[p[0], float(height(p[0], p[1])), p[1]] for p in tri])
    return np.array(tris, dtype=np.float64)


def bank(x, z):
    """Level ground, rising at 45 degrees for x > 60 and z > 60."""
    return np.where((x > 60) & (z > 60), np.minimum(x - 60, z - 60), 0.0)


def rule(**changes):
    """A grass-like rule with test-friendly values, changed by keyword."""
    values = dict(
        kind="grass",
        shape="grass",
        texture="grass",
        density_per_ha=400.0,
        edge_m=(2.0, 60.0),
        max_slope_deg=30.0,
        classes=frozenset(),
        scale=(1.0, 1.0),
        radius_m=0.5,
        sink_m=0.1,
        lod_out_m=100.0,
        variants=2,
    )
    values.update(changes)
    return ScatterRule(**values)


def settings(*rules, seed=7, chunk_m=50.0):
    """Settings around `rules` (one default rule when none)."""
    return ScatterSettings(seed, chunk_m, 32.0, 1.0, tuple(rules) or (rule(),))


def site(classes_at=None):
    """The synthetic site."""
    ground = grid_triangles((-100, 100), (-100, 100), 10.0, bank)
    road = grid_triangles((-100, 100), (-5, 5), 5.0)
    runoff = grid_triangles((0, 20), (5, 15), 5.0)
    xs = np.arange(-100.0, 100.5, 1.0)
    edges = np.concatenate([np.c_[xs, np.full_like(xs, -5.0)], np.c_[xs, np.full_like(xs, 5.0)]])
    fine = np.arange(-100.0, 100.01, 0.2)
    walls = np.c_[fine, np.full_like(fine, 40.0)]
    return Site(
        ground=GroundProbe(ground),
        keepout=GroundProbe(np.concatenate([road, runoff])),
        edges=edges,
        edge_s=np.concatenate([xs + 100.0, xs + 100.0]),
        walls=walls,
        classes_at=classes_at,
    )
