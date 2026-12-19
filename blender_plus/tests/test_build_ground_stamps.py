"""Ground stamps from the placed dressing: footprints by kind, written into the ground paint."""

from dataclasses import replace
from types import SimpleNamespace

import numpy as np

import scatter_site
from stb_plus.build.ground_stamps import (
    BUILT,
    CONTACT_M,
    gathered,
    grounded,
    stamp_sources,
    touching,
)
from stb_plus.build.plan import BuildPlan
from stb_plus.build.terrain_plan import TerrainPart
from stb_plus.scatter import GroundProbe, ScatterBuild, load_scatter_pack
from test_terrain_stamps import ROCK, _paint

GROUND = GroundProbe(
    np.array(
        [
            [[0.0, 0.0, 0.0], [64.0, 0.0, 0.0], [64.0, 0.0, 64.0]],
            [[0.0, 0.0, 0.0], [64.0, 0.0, 64.0], [0.0, 0.0, 64.0]],
        ]
    )
)


def _rock(x, z, height=1.0):
    """Vertices of a little block standing on the ground at (x, z), kn5 frame."""
    corners = [(dx, dy, dz) for dx in (-0.5, 0.5) for dy in (0.0, height) for dz in (-0.5, 0.5)]
    return np.array([(x + dx, dy, z + dz) for dx, dy, dz in corners])


def _plan(**fields):
    """A plan with only the fields the stamps read."""
    plan = BuildPlan([], [], [], {}, None, None)
    return replace(plan, **fields)


def test_touching_keeps_only_vertices_at_the_ground():
    points = touching(GROUND, _rock(10.0, 20.0, height=2.0))
    assert len(points) == 4
    assert np.allclose(points.mean(axis=0), (10.0, 20.0))
    off = np.array([[100.0, 0.0, 100.0], [5.0, CONTACT_M * 2, 5.0]])
    assert len(touching(GROUND, off)) == 0


def test_gathered_stacks_points_by_kind():
    found = gathered(GROUND, [("rock", _rock(5.0, 5.0)), ("rock", _rock(9.0, 9.0))])
    assert set(found) == {"rock"}
    assert len(found["rock"]) == 8


def test_stamp_sources_take_near_scatter_by_kind_and_props_and_edges_as_built():
    mesh = SimpleNamespace
    scatter = SimpleNamespace(
        meshes=[
            mesh(kind="rock", lod_in_m=0.0, positions=_rock(1.0, 1.0)),
            mesh(kind="rock", lod_in_m=200.0, positions=_rock(1.0, 1.0)),
            mesh(kind="grass", lod_in_m=0.0, positions=_rock(2.0, 2.0)),
        ]
    )
    props = SimpleNamespace(meshes=[mesh(positions=_rock(3.0, 3.0))])
    edges = SimpleNamespace(meshes=[mesh(positions=_rock(4.0, 4.0))])
    plan = _plan(scatter=scatter, props=props, edges=edges)
    kinds = [kind for kind, _ in stamp_sources(plan, ["rock", BUILT])]
    assert kinds == ["rock", BUILT, BUILT]
    assert [kind for kind, _ in stamp_sources(plan, ["rock"])] == ["rock"]
    assert stamp_sources(_plan(), [BUILT]) == []


def test_grounded_stamps_the_terrain_paint_round_placed_objects():
    scatter = SimpleNamespace(
        site=SimpleNamespace(ground=GROUND),
        pack=SimpleNamespace(decals=None),
        meshes=[SimpleNamespace(kind="rock", lod_in_m=0.0, positions=_rock(32.0, 32.0))],
    )
    paint = _paint({"rock": ROCK})
    plan = _plan(scatter=scatter, terrain=TerrainPart(None, paint, np.zeros((0, 3))))
    out = grounded(plan)
    assert out.terrain.paint.macro[32, 32, 0] < paint.macro[32, 32, 0]
    assert out.terrain.paint.macro[2, 2, 0] == paint.macro[2, 2, 0]


def test_grounded_leaves_a_plan_without_terrain_scatter_or_stamps_alone():
    scatter = SimpleNamespace(site=SimpleNamespace(ground=GROUND), meshes=[])
    part = TerrainPart(None, _paint({}), np.zeros((0, 3)))
    for plan in (_plan(scatter=scatter), _plan(terrain=part), _plan(scatter=scatter, terrain=part)):
        assert grounded(plan) is plan


def _decal_plan(density=1.0):
    """A plan whose scatter has the desert pack's decal rules and a rock standing at (30, 30)."""
    site = scatter_site.site()
    pack = load_scatter_pack()
    rock = SimpleNamespace(kind="rock", lod_in_m=0.0, positions=_rock(30.0, 30.0))
    scatter = ScatterBuild(pack, [rock], {}, site)
    part = TerrainPart(None, _paint({"rock": ROCK}), np.zeros((0, 3)))
    preset = SimpleNamespace(scatter_density=density)
    return _plan(scatter=scatter, terrain=part, preset=preset)


def test_grounded_lays_the_decals_on_the_same_footprints():
    out = grounded(_decal_plan())
    assert out.decals is not None
    assert out.decals.counts["decal"] > 0
    assert {m.kind for m in out.decals.meshes} == {"decal"}
    assert out.decals.pack is out.scatter.pack
    near = np.concatenate([m.positions[:, [0, 2]] for m in out.decals.meshes])
    assert np.linalg.norm(near - (30.0, 30.0), axis=1).max() < 10.0


def test_grounded_leaves_the_decals_out_when_asked_or_when_the_preset_thins_them_to_none():
    assert grounded(_decal_plan(), decals=False).decals is None
    assert grounded(_decal_plan(density=0.0)).decals is None
