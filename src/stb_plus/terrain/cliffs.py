"""Cliffs: where a slope is too steep for loose ground to hold, the rock stands bare.

Gravity decides what a slope can keep. Weathered soil stays on a slope up to
`SOIL_HOLD`; steeper than that it creeps and washes off faster than it forms, and
the bedrock shows. Loose debris stands up to its angle of repose (`REPOSE`). Here,
on the eroded working grid:

1. Exposure: where the ground is steeper than `SOIL_HOLD`, the rock is bare (0..1,
   widened a little so a face's lip and foot belong to it too).
2. Strata: the bedrock is layered, in beds of varied thickness that dip gently and
   warp. Hard beds stand as near-vertical faces above ledges: a bed's heights are
   remapped through a steep power curve, so most of the bed becomes a ledge (its
   tread) and its top part a face (its riser). Soft beds weather back to a plain
   slope. Hardness also wanders from place to place, so one slope is a sheer wall
   and the next a broken, stepped one.
3. Rockfall: `RETAINED` of the rock cut from the faces stays as loose debris, and
   the debris (never the rock) slides to lower neighbours wherever it stands steeper
   than its repose, off the faces and ledges, until it rests at their feet as aprons.

Heights change only as far as the erosion mask allows, clamped to `CLIFF_CUT_M`
times the strength; where the mask holds the ground still (the editor's ground) its
steep slopes are still marked bare rock, for the paint. The same heights, mask and
seed give the same cliffs.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.erosion import SHIFTS, ErosionOptions, inflow, shifted
from stb_plus.terrain.heights import smoothstep
from stb_plus.terrain.noise import value_noise
from stb_plus.terrain.relief import box_mean

SOIL_HOLD = 0.36
"""Steepest slope (rise over run) weathered soil stays on, about 20 degrees."""
EXPOSE_SPAN = 0.15
"""Slope above `SOIL_HOLD` over which the rock goes from covered to fully bare."""
EXPOSE_WIDEN_CELLS = 1
"""Half-width of the blur that spreads the exposure over a face's lip and foot, cells."""
REPOSE = 0.65
"""Steepest slope loose debris rests at (its angle of repose), about 33 degrees."""
BED_M = 15.0
"""Mean thickness of a bed of rock, metres."""
BED_SPREAD = 0.5
"""How far a bed's thickness varies either way, as a share of `BED_M`."""
HARD_SHARE = 0.55
"""Share of the beds that are hard enough to stand as faces."""
HARD_POWER = 5.0
"""Power of a hard bed's curve: higher gives a wider ledge and a sheerer face."""
SOFT_POWER = 1.3
"""Power of a soft bed's curve: close to 1, the slope stays a slope."""
DIP = 0.04
"""Dip of the beds (rise over run), in a seeded direction."""
WARP_M = 3.0
"""How far the beds warp up and down, metres."""
WARP_WAVELENGTH_M = 180.0
"""Size of the beds' warps, metres."""
ROCKY_WAVELENGTH_M = 120.0
"""Size of the patches where rock is harder or softer, metres."""
RETAINED = 0.35
"""Share of the rock cut from a face that stays as loose debris (the rest weathers away)."""
SHED = 0.95
"""How much less steep debris rests on bare rock than on soil: ledges shed it to the foot."""
SLIDE_RATE = 0.5
"""Share of the debris standing above its repose that moves to a lower neighbour per step."""
SLIDE_STEPS = 60
"""Steps of rockfall, enough for debris to run off a face several cells high."""
SCREE_FROM_M = 0.1
"""Debris depth where scree starts to show, metres."""
SCREE_FULL_M = 1.0
"""Debris depth at which the ground is all scree, metres."""
CLIFF_CUT_M = 8.0
"""Largest height change by the cliffs either way at strength 1, metres."""
SEED = 6100
"""Seed offset of the strata and hardness, apart from the other noise."""
LONG = 1 << 31
"""Seeds are taken modulo this, so a negative seed or elevation still seeds the generator."""


@dataclass(frozen=True)
class Cliffs:
    """The cliffs cut into a height grid.

    Attributes:
        heights: (rows, cols) heights with faces, ledges and debris, metres.
        cliff: (rows, cols) 0..1 bare rock (faces and ledges not buried by debris).
        scree: (rows, cols) 0..1 loose debris lying on the ground.

    """

    heights: np.ndarray = field(repr=False)
    cliff: np.ndarray = field(repr=False)
    scree: np.ndarray = field(repr=False)


@dataclass(frozen=True)
class Strata:
    """Beds of rock by elevation: their floors from the lowest, and which are hard.

    Attributes:
        floors: (n + 1,) elevation of each bed's floor, rising; the last is the top's.
        hard: (n,) whether each bed stands as a face.

    """

    floors: np.ndarray = field(repr=False)
    hard: np.ndarray = field(repr=False)

    def split(self, elevation: np.ndarray) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """(bed index, floor, thickness) at each elevation; elevations must lie in the beds."""
        index = np.clip(np.searchsorted(self.floors, elevation, side="right") - 1, 0,
                        len(self.hard) - 1)  # fmt: skip
        floor = self.floors[index]
        return index, floor, self.floors[index + 1] - floor


def strata(low: float, high: float, seed: int) -> Strata:
    """Beds of rock covering elevations `low` to `high` (two beds' margin each way).

    The beds start on a whole multiple of `BED_M`, so the same seed lays the same
    beds under any ground in that range.
    """
    start = BED_M * (np.floor(low / BED_M) - 2.0)
    count = int(np.ceil((high - start) / (BED_M * (1.0 - BED_SPREAD)))) + 2
    rng = np.random.default_rng([(seed + SEED) % LONG, int(start // BED_M) % LONG])
    thickness = BED_M * (1.0 + BED_SPREAD * (2.0 * rng.random(count) - 1.0))
    floors = start + np.concatenate([[0.0], np.cumsum(thickness)])
    return Strata(floors, rng.random(count) < HARD_SHARE)


def exposure(heights: np.ndarray, cell_m: float) -> np.ndarray:
    """(rows, cols) 0..1 how bare the rock is: where the ground is too steep for soil."""
    rise_z, rise_x = np.gradient(box_mean(heights, 1), cell_m)
    bare = smoothstep((np.hypot(rise_x, rise_z) - SOIL_HOLD) / EXPOSE_SPAN)
    return np.asarray(np.maximum(bare, box_mean(bare, EXPOSE_WIDEN_CELLS)))


def bedding(shape: tuple[int, int], cell_m: float, seed: int) -> tuple[np.ndarray, np.ndarray]:
    """(lift, power share): how far the beds stand above level, and how hard the rock is.

    `lift` (metres) dips the beds in a seeded direction and warps them; `power share`
    (0..1) scales each bed's curve from a plain slope (0) to its own power (1).
    """
    rows, cols = shape
    xs, zs = np.arange(cols) * cell_m, np.arange(rows) * cell_m
    angle = np.random.default_rng((seed + SEED) % LONG).random() * 2.0 * np.pi
    dip = DIP * (np.cos(angle) * xs[None, :] + np.sin(angle) * zs[:, None])
    warp = WARP_M * value_noise(xs, zs, WARP_WAVELENGTH_M, seed + SEED + 1)
    rocky = value_noise(xs, zs, ROCKY_WAVELENGTH_M, seed + SEED + 2)
    return np.asarray(dip + warp), np.asarray(np.clip(0.8 + 0.5 * rocky, 0.0, 1.0))


def stepped(heights: np.ndarray, cell_m: float, seed: int) -> np.ndarray:
    """`heights` with every bed remapped to a ledge and a face (hard) or a slope (soft)."""
    lift, share = bedding(heights.shape, cell_m, seed)
    lifted = heights + lift
    beds = strata(float(lifted.min()), float(lifted.max()), seed)
    index, floor, thickness = beds.split(lifted)
    power = 1.0 + share * (np.where(beds.hard[index], HARD_POWER, SOFT_POWER) - 1.0)
    within = np.clip((lifted - floor) / thickness, 0.0, 1.0)
    return np.asarray(floor + thickness * within**power - lift)


def slide(rock: np.ndarray, debris: np.ndarray, bare: np.ndarray, cell_m: float) -> np.ndarray:
    """`debris` after `SLIDE_STEPS` of rockfall over `rock`, resting at its repose or flatter.

    On soil it rests at `REPOSE`; on bare rock (`bare`, 0..1) at `SHED` less, so it
    runs off the ledges and piles at the foot. Only debris moves, never more than a
    cell holds, and none leaves the grid.
    """
    loose = np.array(debris, dtype=np.float64)
    hold = REPOSE * (1.0 - SHED * bare) * cell_m
    for _ in range(SLIDE_STEPS):
        surface = rock + loose
        out = np.empty((len(SHIFTS), *rock.shape))
        for k, step in enumerate(SHIFTS):
            excess = surface - shifted(surface, step) - hold
            out[k] = 0.25 * SLIDE_RATE * np.maximum(excess, 0.0)
        total = out.sum(axis=0)
        out *= np.minimum(1.0, loose / np.maximum(total, 1e-12))
        loose = np.maximum(loose - out.sum(axis=0) + inflow(out), 0.0)
    return loose


def cliff_faces(
    heights: np.ndarray, cell_m: float, mask: np.ndarray, options: ErosionOptions
) -> Cliffs:
    """`heights` (metres, `cell_m` apart) with cliffs where `mask` allows; see the module.

    Strength 0 (or below) leaves the heights as they are, with no cliff or scree.
    """
    ground = np.asarray(heights, dtype=np.float64)
    if options.strength <= 0.0:
        return Cliffs(ground.copy(), np.zeros(ground.shape), np.zeros(ground.shape))
    # Step 1: where the rock is bare, it is stepped into ledges and faces (where the
    # mask lets the ground move; elsewhere it is only marked bare, for the paint).
    bare = exposure(ground, cell_m) * min(options.strength, 1.0)
    rock = ground + bare * mask * (stepped(ground, cell_m, options.seed) - ground)
    # Step 2: what the faces lost falls and slides to rest at their feet.
    loose = slide(rock, RETAINED * np.maximum(ground - rock, 0.0), bare, cell_m)
    limit = CLIFF_CUT_M * options.strength
    # why: the rock's change is already masked; masking it again would square the fade.
    change = np.clip(rock - ground + loose * mask, -limit, limit)
    scree = smoothstep((loose - SCREE_FROM_M) / (SCREE_FULL_M - SCREE_FROM_M)) * mask
    return Cliffs(ground + change, np.asarray(bare * (1.0 - scree)), np.asarray(scree))
