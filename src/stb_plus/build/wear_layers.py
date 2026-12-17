"""The continuous wear of the road, per texel: rubber, dust, marbles, paving and tone.

Each layer is a field over a `Block` (the road place of every texel of one strip):

- rubber: laid by the racing line in two wheel tracks and a broad band, the base level
  everywhere plus more where the line's loads pass the editor's thresholds (cornering
  and braking above 0.7 g, throttle above 0.4 g), narrower the faster the cars go;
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

RUBBER_BASE = 0.35
"""Rubber on the line where the cars only cruise (share of full)."""
RUBBER_THRESHOLDS_G = {"cornering": 0.7, "braking": 0.7, "accel": 0.4}
"""Loads above which the line lays extra rubber (the editor's wear rules)."""
RUBBER_FULL_EXCESS_G = 0.35
"""g above its threshold at which a load lays full rubber."""
RUBBER_SPREAD_M = {"slow": 1.2, "fast": 0.55}
"""Spread (standard deviation) of the broad rubber band at slow and fast speeds."""
SPEED_MPS = {"slow": 20.0, "fast": 60.0}
"""Speeds that count as slow and fast for the spread."""
WHEEL_TRACK_SPREAD_M = 0.32
"""Spread of each wheel track's rubber."""
WHEEL_SHARE = 0.6
"""Share of the rubber laid in the two wheel tracks; the rest is the broad band."""
WHEEL_OFFSET_M = 0.8
"""Half a car's track."""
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
    """Rubber laid by the racing line, per texel; `loads` holds per-row g and speed."""
    # Step 1: how much rubber the line lays at each row.
    extra = np.zeros_like(block.s)
    for name, threshold in RUBBER_THRESHOLDS_G.items():
        excess = np.clip((loads[name] - threshold) / RUBBER_FULL_EXCESS_G, 0.0, 1.0)
        extra = np.maximum(extra, excess)
    level = RUBBER_BASE + (1.0 - RUBBER_BASE) * extra
    # Step 2: its spread across the road, tighter at speed.
    fast = np.clip(
        (loads["speed"] - SPEED_MPS["slow"]) / (SPEED_MPS["fast"] - SPEED_MPS["slow"]), 0.0, 1.0
    )
    spread = RUBBER_SPREAD_M["slow"] + (RUBBER_SPREAD_M["fast"] - RUBBER_SPREAD_M["slow"]) * fast
    d = block.x - block.line
    broad = np.exp(-0.5 * (d / spread) ** 2)
    wheels = np.maximum(
        np.exp(-0.5 * ((d - WHEEL_OFFSET_M) / WHEEL_TRACK_SPREAD_M) ** 2),
        np.exp(-0.5 * ((d + WHEEL_OFFSET_M) / WHEEL_TRACK_SPREAD_M) ** 2),
    )
    return np.asarray(level * (WHEEL_SHARE * wheels + (1.0 - WHEEL_SHARE) * broad))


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
