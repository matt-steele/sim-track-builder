"""The continuous wear of the road, per texel: rubber, dust, marbles, paving and tone.

Each layer is a field over a `Block` (the road place of every texel of one strip):

- rubber: laid by the cars where the load goes (`rubber`): the outside wheels only in
  corners, as narrow as the line is critical; a braking gradient along the road; a
  merged broad band where cruising;
- marbles: rubber crumbs swept off-line, on the outside of corners;
- dust: windblown grit that settles towards the edges where tyres never sweep;
- paving: the lane joints a paver leaves (lines along the road), and a slightly
  different tone for each lane and each day's run between seams;
- tone: broad, quiet variation that hides the detail texture's 2 m repeat.

Every field is in [0, 1] except tone, a colour multiplier near 1.
"""

from __future__ import annotations

import numpy as np

from stb_plus.build.wear_noise import NoiseSpec, cell_random, fbm, hash_unit, value_noise
from stb_plus.build.wear_paint import SEAM_HALF_WIDTH_M, Block, coverage

RUBBER_BASE = 0.3
"""Rubber each wheel lays where the cars only cruise (share of full)."""
RUBBER_THRESHOLDS_G = {"cornering": 0.7, "braking": 0.7, "accel": 0.4}
"""Loads above which the wear rules count a zone as hard (the editor's own wear rules)."""
LATERAL_G = (0.2, 1.4)
"""Lateral g where the outside wheel starts to lay extra rubber, and where it is full."""
BRAKING_FULL_G = 0.9
"""Blurred braking power (g times speed over 60 m/s) that lays full rubber."""
ACCEL_G = (0.1, 0.6)
"""Throttle g where exit rubber starts and where it is full (it never passes `EXIT_LEVEL`)."""
EXIT_LEVEL = 0.6
"""Most rubber the throttle lays on its own."""
HALF_TRACK_M = 0.8
"""Half a car's track: the wheels' distance from the middle of the car."""
TYRE_SPREAD_M = 0.12
"""Spread of one tyre's own contact patch."""
LINE_SPREAD_M = {"loose": 0.7, "tight": 0.18}
"""Spread of the lines drivers take: loose where any line will do (cruising), tight
where the line is critical (hard corners): different drivers, cars and laps."""
LATERAL_REF_G = 1.2
"""Lateral g at which the line is as tight as it gets."""
SPEED_MPS = {"slow": 20.0, "fast": 60.0}
"""Speeds that count as slow and fast for the line's precision."""
BRAKING_SPREAD_M = (0.9, 0.55)
"""Spread across the road of braking rubber at slow and fast speeds (both wheels merge)."""
INNER_LEFT = 0.0
"""Share of cruising rubber the unloaded inside wheel still lays at full lateral load."""
WANDER = NoiseSpec(25.0, 67, octaves=2)
"""How the typical line drifts along the lap."""
WANDER_M = 0.18
"""Largest drift of the typical line either side."""
STREAKS = NoiseSpec(0.45, 73, octaves=2)
"""Streaks of the rubber, stretched `STREAK_STRETCH` times along the road."""
STREAK_STRETCH = 10.0
"""How much longer along the road a streak is than across."""
STREAK_DEPTH = 0.25
"""How much the streaks break a full band up."""
MARBLES_GAP_M = 1.6
"""Marbles start this far outside the racing line."""
MARBLES_CELL_M = 0.05
"""Size of one marble crumb."""
MARBLES_DENSITY = 0.05
"""Share of crumb cells holding a crumb at full cornering load."""
MARBLES_EDGE_M = 0.3
"""Marbles thin out over this distance from the road edge, where dust takes over."""
DUST_REACH_M = 0.7
"""Dust thins out over this distance from each road edge."""
DUST_NOISE = NoiseSpec(0.6, 71, octaves=3)
"""Breaks the dust line up into drifts."""
LANE_WIDTH_M = 4.2
"""Width of one paving lane (a paver's screed); joints run between lanes."""
JOINT_MEANDER = NoiseSpec(6.0, 83)
"""Wander of a lane joint along the road."""
JOINT_MEANDER_M = 0.05
"""How far a lane joint wanders either side."""
LANE_TONE = 0.035
"""Largest tone difference between lanes and between days' runs."""
TONE_NOISE = (NoiseSpec(14.0, 97, octaves=2), NoiseSpec(3.5, 101, octaves=3))
"""Broad and medium tone variation."""
TONE_AMPLITUDE = (0.06, 0.04)
"""Strength of each tone noise, as a colour multiplier."""


def rubber(block: Block, loads: dict[str, np.ndarray]) -> np.ndarray:
    """Rubber laid by the cars, per texel; `loads` holds per-row g, speed and turn.

    Three things lay it, each by where the load goes: the outside wheels in corners
    (one strip, narrower the more critical the line), the braking zone (a gradient
    along the road across both wheels' merged band) and the exit throttle. Where
    nothing is hard, both wheels run loose and their rubber merges into one band.
    """
    # Step 1: the line's precision: loose when cruising, tight in fast, hard corners.
    fast = np.clip(
        (loads["speed"] - SPEED_MPS["slow"]) / (SPEED_MPS["fast"] - SPEED_MPS["slow"]), 0.0, 1.0
    )
    lateral = np.clip((loads["cornering"] - LATERAL_G[0]) / (LATERAL_G[1] - LATERAL_G[0]), 0, 1)
    # why: speed matters through g: a fast corner pulls more g, so it is already tighter.
    critical = np.clip(loads["cornering"] / LATERAL_REF_G, 0.0, 1.0)
    loose, tight = LINE_SPREAD_M["loose"], LINE_SPREAD_M["tight"]
    spread = loose - (loose - tight) * critical
    sigma = np.sqrt(TYRE_SPREAD_M**2 + spread**2)
    # Step 2: cornering: the outside wheel takes the load, the inside wheel unloads.
    centre = block.line + WANDER_M * value_noise(block.s, np.zeros_like(block.s), WANDER)
    # why: a straight (turn 0) still has two wheels, one each side, not both on the line.
    outside = np.where(loads["turn"] == 0.0, 1.0, -np.sign(loads["turn"]))
    outer = centre + outside * HALF_TRACK_M
    inner = centre - outside * HALF_TRACK_M
    outer_level = RUBBER_BASE + (1.0 - RUBBER_BASE) * lateral
    inner_level = RUBBER_BASE * (1.0 - lateral * (1.0 - INNER_LEFT))
    corner = outer_level * _gauss(block.x - outer, sigma) + inner_level * _gauss(
        block.x - inner, sigma
    )
    # Step 3: braking and throttle: one merged band, laid where the load is.
    broad = BRAKING_SPREAD_M[0] + (BRAKING_SPREAD_M[1] - BRAKING_SPREAD_M[0]) * fast
    band = _gauss(block.x - centre, broad)
    braking = np.clip(loads["brake_zone"] / BRAKING_FULL_G, 0.0, 1.0) * band
    throttle = np.clip((loads["accel"] - ACCEL_G[0]) / (ACCEL_G[1] - ACCEL_G[0]), 0.0, 1.0)
    # Step 4: combine without passing full, then break the band into streaks.
    total = 1.0 - (1.0 - np.clip(corner, 0.0, 1.0)) * (1.0 - braking)
    total = 1.0 - (1.0 - total) * (1.0 - EXIT_LEVEL * throttle * band)
    streaks = fbm(block.s / STREAK_STRETCH, block.x, STREAKS) * 0.5 + 0.5
    return np.asarray(total * (1.0 - STREAK_DEPTH * (1.0 - np.clip(streaks, 0.0, 1.0))))


def _gauss(distance: np.ndarray, sigma: np.ndarray | float) -> np.ndarray:
    """A bell of spread `sigma` around zero distance, 1 at its middle."""
    return np.asarray(np.exp(-0.5 * (distance / sigma) ** 2))


def marbles(block: Block, loads: dict[str, np.ndarray]) -> np.ndarray:
    """Rubber crumbs outside the line in corners: sparse dots, denser the harder the corner."""
    # The outside of a left turn (turn +1) is to the right, at smaller x.
    outside = -loads["turn"] * (block.x - block.line) - MARBLES_GAP_M
    edge = np.minimum(block.x, block.width - block.x)
    zone = np.clip(outside / MARBLES_GAP_M, 0.0, 1.0) * np.clip(edge / MARBLES_EDGE_M, 0.0, 1.0)
    load = np.clip(loads["cornering"] - RUBBER_THRESHOLDS_G["cornering"], 0.0, 1.0)
    density = MARBLES_DENSITY * zone * load / (1.0 - RUBBER_THRESHOLDS_G["cornering"])
    crumbs = cell_random(block.s, block.x, MARBLES_CELL_M, 61) < density
    return np.asarray(crumbs.astype(np.float64))


def dust(block: Block) -> np.ndarray:
    """Grit near the edges: full at an edge, thinning over `DUST_REACH_M`, in drifts."""
    edge = np.minimum(block.x, block.width - block.x)
    drift = 0.55 + 0.45 * fbm(block.s, block.x, DUST_NOISE)
    return np.asarray(np.exp(-edge / DUST_REACH_M) * drift)


def lanes(block: Block, seams: tuple[float, ...]) -> tuple[np.ndarray, np.ndarray]:
    """(joint lines, lane tone multiplier): paver lanes across, days' runs along."""
    # Step 1: lanes of about `LANE_WIDTH_M` across the local width.
    count = np.maximum(1, np.rint(block.width / LANE_WIDTH_M))
    wander = JOINT_MEANDER_M * value_noise(block.s, np.zeros_like(block.s), JOINT_MEANDER)
    position = (block.x - wander) / block.width * count
    lane = np.clip(np.floor(position), 0, count - 1)
    to_joint = np.abs(position - np.rint(position)) * block.width / count
    inner = (np.rint(position) > 0) & (np.rint(position) < count)
    joints = coverage(to_joint, SEAM_HALF_WIDTH_M, block.texel_m) * inner
    # Step 2: each lane and each run between seams gets its own tone.
    run = np.searchsorted(np.asarray(seams), block.s[:, 0])[:, None]
    tone = 1.0 + LANE_TONE * (hash_unit(lane.astype(np.int64), run, 89) * 2.0 - 1.0)
    return np.asarray(joints), np.asarray(tone)


def tone(block: Block, lap_m: float) -> np.ndarray:
    """Broad colour variation, as a multiplier near 1, joined at the start line on a lap."""
    total = np.ones(np.broadcast(block.s, block.x).shape)
    for spec, amplitude in zip(TONE_NOISE, TONE_AMPLITUDE, strict=True):
        lap_spec = NoiseSpec(spec.cell_m, spec.seed, spec.octaves, lap_m)
        total += amplitude * fbm(block.s, block.x, lap_spec)
    return total
