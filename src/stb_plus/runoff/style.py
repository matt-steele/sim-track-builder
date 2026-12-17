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
class Stripe:
    """One colour of a painted band, `width_m` of run-off wide.

    `material` is a catalogue recipe (one of the library's `runoff_paint_*`) whose
    flat diffuse is the paint.
    """

    material: str
    width_m: float


@dataclass(frozen=True)
class PaintBand:
    """A painted strip on paved run-off right behind the kerbs (TRACKSIDE.md, section 3).

    `stripes` are laid outward from the kerb, nearest first, so a band can be one
    colour (green) or several side by side (Paul Ricard's blue, then red). The band
    covers the run-off within `width_m` (the stripes' total) of a kerb; its border
    and the seams between stripes are soft over `edge_m`; `wear` is the most paint
    worn back to the asphalt in patches about `wear_m` across.
    """

    stripes: tuple[Stripe, ...]
    edge_m: float
    wear: float
    wear_m: float

    @property
    def width_m(self) -> float:
        """The band's whole width: every stripe's, side by side."""
        return sum(stripe.width_m for stripe in self.stripes)

    @property
    def materials(self) -> tuple[str, ...]:
        """Each stripe's paint recipe, nearest the kerb first."""
        return tuple(stripe.material for stripe in self.stripes)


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
    paint: PaintBand | None = None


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
GREEN_BAND = PaintBand((Stripe("runoff_paint_green", 2.0),), edge_m=0.12, wear=0.35, wear_m=2.5)
"""The default band: 2 m of green (Bahrain, Abu Dhabi, Barcelona; FIA artificial grass is
at least 1.8 m wide)."""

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
            paint=GREEN_BAND,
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
with a green painted band 2 m wide behind the kerbs, rubber streaks near the road
and desert dust far from it; gravel and sand take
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
