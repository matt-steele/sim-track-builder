"""Which library material draws each run-off surface, and how its macro colour is made.

The editor draws its run-off areas with three physics surfaces: paved `RUNOFF`,
`GRAVEL` and `SAND` (`csp/roles.py` reads the same classes). Each gets one recipe from
the asset library's catalogue (a CC0 scan as the tiling detail, at its real size)
and one `MacroStyle`: the per-track colour that the detail multiplies, which breaks
the tiling and puts wear where cars leave the road (docs/reference/TRACKSIDE.md,
sections 3 and 6). Grass is not here: the terrain stage owns the editor's ground.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class Streaks:
    """Long marks along the track: tyre ruts in loose ground, rubber on paved run-off.

    Marks run along the road (`length_m`) and are narrow across it (`width_m`);
    `cover` is the share of ground they cover right at the road edge, fading over
    `reach_m` from it. A mark multiplies the colour by `shade` at its darkest.
    """

    shade: float
    length_m: float
    width_m: float
    cover: float
    reach_m: float


@dataclass(frozen=True)
class MacroStyle:
    """The macro colour of one surface, as factors on the scanned detail (1 is as scanned).

    `level` is the mean factor, `tint` an RGB factor on the whole surface, `variation`
    the amplitude of the patchy brightness noise (two scales, `patch_m` and four
    times it) and `hue` that of its warm-cool shift. Within `edge_m` of the road
    edge the ground is disturbed: its factor is multiplied by `edge_shade`. Beyond
    it, `dust` (RGB factors) creeps in over `dust_m`: the dirt that settles on
    run-off far from the racing line.
    """

    level: float
    tint: tuple[float, float, float]
    variation: float
    patch_m: float
    hue: float
    edge_m: float
    edge_shade: float
    dust: tuple[float, float, float]
    dust_m: float
    streaks: Streaks


@dataclass(frozen=True)
class SurfaceStyle:
    """One run-off surface: its physics key, catalogue material, mesh prefix and macro."""

    surface: str
    material: str
    prefix: str
    macro: MacroStyle


NO_DUST = (1.0, 1.0, 1.0)
"""Dust factors that leave the colour as it is."""
NO_TINT = NO_DUST
"""Tint factors that leave the colour as it is."""
STYLES = (
    SurfaceStyle(
        "RUNOFF",
        "asphalt_sealed",
        "polish_paved_",
        MacroStyle(
            level=0.82,
            tint=NO_TINT,
            variation=0.08,
            patch_m=9.0,
            hue=0.02,
            edge_m=2.5,
            edge_shade=0.9,
            dust=(1.14, 1.08, 0.97),
            dust_m=18.0,
            streaks=Streaks(shade=0.45, length_m=16.0, width_m=0.35, cover=0.35, reach_m=9.0),
        ),
    ),
    SurfaceStyle(
        "GRAVEL",
        "runoff_gravel_trap",
        "polish_gravel_",
        MacroStyle(
            level=0.86,
            tint=(0.94, 0.97, 1.0),
            variation=0.22,
            patch_m=7.0,
            hue=0.03,
            edge_m=3.0,
            edge_shade=0.86,
            dust=NO_DUST,
            dust_m=1.0,
            streaks=Streaks(shade=0.6, length_m=22.0, width_m=0.3, cover=0.35, reach_m=14.0),
        ),
    ),
    SurfaceStyle(
        "SAND",
        "runoff_sand_trap",
        "polish_sand_",
        MacroStyle(
            level=0.9,
            tint=NO_TINT,
            variation=0.18,
            patch_m=11.0,
            hue=0.02,
            edge_m=2.0,
            edge_shade=0.9,
            dust=NO_DUST,
            dust_m=1.0,
            streaks=Streaks(shade=0.8, length_m=18.0, width_m=0.35, cover=0.22, reach_m=10.0),
        ),
    ),
)
"""Every run-off surface the export restyles, in the order its materials are appended.

Paved run-off takes the crack-sealed asphalt (older run-off, TRACKSIDE.md section 3)
with rubber streaks near the road and desert dust far from it; gravel and sand take
the traps' scans with tyre ruts; gravel is cooled a little so it reads apart from
the warmer sand at a distance.
"""


def style_for(surface: str) -> SurfaceStyle | None:
    """The style of the physics surface key `surface`, or None if it is not run-off."""
    return next((style for style in STYLES if style.surface == surface), None)


SERVICE = SurfaceStyle(
    "SERVICE",
    "asphalt_sealed",
    "polish_service_",
    MacroStyle(
        level=0.72,
        tint=(1.0, 0.98, 0.95),
        variation=0.14,
        patch_m=6.0,
        hue=0.03,
        edge_m=0.9,
        edge_shade=0.92,
        dust=(1.3, 1.18, 0.98),
        dust_m=1.4,
        streaks=Streaks(shade=0.78, length_m=25.0, width_m=0.3, cover=0.3, reach_m=1.6),
    ),
)
"""The service road: old sealed asphalt (the catalogue's recipe for access roads).

Its macro reads the distance from the road's own centreline: a darker oil band down
the middle (the "edge" band, here round the centre), tyre polish near it, and desert
dust blown in toward both edges from 0.9 m out (the road is 4 m wide). Not in
`STYLES`: no physics surface is restyled by it.
"""


LANE = SurfaceStyle(
    "ROAD",
    "asphalt_pit",
    "polish_lane_",
    MacroStyle(
        level=0.8,
        tint=NO_TINT,
        variation=0.08,
        patch_m=8.0,
        hue=0.02,
        edge_m=1.0,
        edge_shade=0.95,
        dust=(1.08, 1.04, 0.98),
        dust_m=30.0,
        streaks=Streaks(shade=0.7, length_m=20.0, width_m=0.3, cover=0.2, reach_m=3.0),
    ),
)
"""Road the polished lap road does not cover: the pit lane (its ROAD and PIT meshes),
joining roads and spurs, drawn over copies of their own physics meshes (Matt's rule of
19 Dec 2026: polished road from every road physics mesh). Pit-lane asphalt, a little
rubber where cars leave the lap, and dust far from it. Not in `STYLES`: the lap road's
ROAD meshes are not run-off, and the copies take only what the lap road leaves.
"""
