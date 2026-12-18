"""Erosion of a height grid: running water cuts gullies and drops fans, slopes slump.

A simulation in plain numpy (Matt's decision, 17 Dec 2026: no third-party add-on),
the same on every run for the same heights, options and seed. Two processes, as on
real ground:

- Hydraulic: rain falls on every cell, flows to lower neighbours through virtual
  pipes (a shallow-water model on the grid), picks soil up where it runs fast down
  a slope and drops it where it slows, then evaporates. Water gathers by itself,
  fills hollows and spills on, so the gullies it cuts join into drainage lines.
- Thermal: where a slope is steeper than loose soil can stand (the talus angle),
  soil slides to the lower neighbour, which softens the gullies' banks into scree.

`mask` (0..1 per cell) scales how much each cell's height may change. Water still
runs over cells whose mask is 0 (the editor's ground), it just cannot move them, so
the caller fades erosion to nothing at the border and the seam stays exact. The
height change is also clamped to `max_cut_m` either way, so no input can dig a pit.
"""

from __future__ import annotations

from dataclasses import dataclass, field

import numpy as np

from stb_plus.terrain.noise import value_noise

GRAVITY = 9.81
"""Metres per second squared."""
TIME_SHARE = 0.4
"""Time step as a share of the fastest stable one, sqrt(cell / gravity)."""
RAIN_M = 0.006
"""Rain on each cell per step, metres of water (varied by `RAIN_VARIATION`)."""
RAIN_VARIATION = 0.5
"""Share of the rain that varies from place to place (seeded noise)."""
RAIN_PATCH_CELLS = 12.0
"""Size of the rain's patches, cells."""
EVAPORATION = 0.03
"""Share of each cell's water lost per step."""
CAPACITY = 0.02
"""Metres of soil a metre-per-second flow can carry down a 45 degree slope, per metre of water."""
MIN_TILT = 0.02
"""Lowest slope (as a sine) used for the carrying capacity, so flat water still carries a little."""
DISSOLVE = 0.35
"""Share of the spare capacity filled from the ground per step."""
DEPOSIT = 0.25
"""Share of the load above capacity dropped per step."""
DEPTH_FULL_M = 0.05
"""Water depth at which a flow carries its full capacity; shallower sheets carry less."""
TALUS = 0.75
"""Steepest slope (rise over run) loose soil stands at, about 37 degrees."""
THERMAL_RATE = 0.25
"""Share of the excess above the talus slope moved to a lower neighbour per step."""
SHIFTS = ((0, -1), (0, 1), (-1, 0), (1, 0))
"""(row, column) steps to the west, east, south and north neighbours."""


@dataclass(frozen=True)
class ErosionOptions:
    """How hard the terrain is eroded: the terrain stage's exposed parameters.

    Attributes:
        strength: scales the depth of cut and fill; 0 turns erosion off, 1 is the
            default look, 2 a badland.
        seed: varies where the rain falls, so the same hills erode into other gullies.
        steps: hydraulic steps (more lets water gather into longer drainage lines).
        thermal_steps: slumping steps after the water.
        max_cut_m: the largest height change either way at strength 1, metres.

    """

    strength: float = 1.0
    seed: int = 0
    steps: int = 90
    thermal_steps: int = 10
    max_cut_m: float = 2.5


@dataclass(frozen=True)
class Eroded:
    """An eroded height grid and what the water did.

    Attributes:
        heights: (rows, cols) heights after erosion, metres.
        flow: (rows, cols) 0..1 how much water ran through each cell (log scale): the
            drainage lines, for paint and scatter.

    """

    heights: np.ndarray = field(repr=False)
    flow: np.ndarray = field(repr=False)


def shifted(grid: np.ndarray, step: tuple[int, int]) -> np.ndarray:
    """`grid` read one cell away at (row, column) `step`; edge cells read themselves."""
    padded = np.pad(grid, 1, mode="edge")
    rows, cols = grid.shape
    return padded[1 + step[0] : 1 + step[0] + rows, 1 + step[1] : 1 + step[1] + cols]


def rain(shape: tuple[int, int], seed: int) -> np.ndarray:
    """(rows, cols) rain per step, metres: `RAIN_M` on average, in seeded patches."""
    rows, cols = shape
    patches = value_noise(np.arange(cols), np.arange(rows), RAIN_PATCH_CELLS, seed)
    return np.asarray(RAIN_M * (1.0 + RAIN_VARIATION * patches))


def outflow(flux: np.ndarray, surface: np.ndarray, water: np.ndarray, cell_m: float) -> np.ndarray:
    """(4, rows, cols) water leaving each cell towards `SHIFTS` per second, cubic metres.

    Each pipe speeds up with the drop in water surface to its neighbour; together
    they never take more water than the cell holds. Nothing leaves across the grid's edge.
    """
    dt = TIME_SHARE * float(np.sqrt(cell_m / GRAVITY))
    out = np.empty_like(flux)
    for k, step in enumerate(SHIFTS):
        drop = surface - shifted(surface, step)
        out[k] = np.maximum(0.0, flux[k] + dt * GRAVITY * cell_m * drop)
    total = out.sum(axis=0) * dt
    scale = np.minimum(1.0, water * cell_m * cell_m / np.maximum(total, 1e-12))
    return np.asarray(out * scale)


def inflow(flux: np.ndarray) -> np.ndarray:
    """(rows, cols) water arriving in each cell from its four neighbours per second."""
    total = np.zeros(flux.shape[1:])
    west, east, south, north = flux
    total[:, 1:] += east[:, :-1]
    total[:, :-1] += west[:, 1:]
    total[1:, :] += north[:-1, :]
    total[:-1, :] += south[1:, :]
    return total


def velocity(flux: np.ndarray, depth: np.ndarray, cell_m: float) -> tuple[np.ndarray, np.ndarray]:
    """(east, north) speed of the water in each cell, metres per second.

    The mean of what crosses the cell's two faces each way, over the water's depth.
    """
    west, east, south, north = flux
    through_x = np.zeros(depth.shape)
    through_x[:, 1:] += east[:, :-1] - west[:, 1:]
    through_x += east - west
    through_y = np.zeros(depth.shape)
    through_y[1:, :] += north[:-1, :] - south[1:, :]
    through_y += north - south
    section = 2.0 * cell_m * np.maximum(depth, 1e-4)
    return through_x / section, through_y / section


def tilt(heights: np.ndarray, cell_m: float) -> np.ndarray:
    """Sine of each cell's slope angle, from central differences (0 flat, 1 a wall)."""
    dx = (shifted(heights, (0, 1)) - shifted(heights, (0, -1))) / (2.0 * cell_m)
    dy = (shifted(heights, (1, 0)) - shifted(heights, (-1, 0))) / (2.0 * cell_m)
    rise = dx * dx + dy * dy
    return np.asarray(np.sqrt(rise / (1.0 + rise)))


def carried(load: np.ndarray, speed: tuple[np.ndarray, np.ndarray], cells: float) -> np.ndarray:
    """`load` moved along the flow: each cell takes the value `cells` of travel upstream.

    `speed` is (east, north) in metres per second and `cells` the time step over the
    cell size, so their product is cells travelled. Bilinear, clamped at the edges.
    """
    rows, cols = load.shape
    r, c = np.meshgrid(np.arange(rows), np.arange(cols), indexing="ij")
    col = np.clip(c - speed[0] * cells, 0.0, cols - 1.0)
    row = np.clip(r - speed[1] * cells, 0.0, rows - 1.0)
    c0 = np.minimum(col.astype(np.int64), cols - 2)
    r0 = np.minimum(row.astype(np.int64), rows - 2)
    fc, fr = col - c0, row - r0
    low = load[r0, c0] * (1.0 - fc) + load[r0, c0 + 1] * fc
    high = load[r0 + 1, c0] * (1.0 - fc) + load[r0 + 1, c0 + 1] * fc
    return np.asarray(low * (1.0 - fr) + high * fr)


def exchange(
    load: np.ndarray, capacity: np.ndarray, mask: np.ndarray
) -> tuple[np.ndarray, np.ndarray]:
    """(height change, new load) as the water picks soil up or drops it, scaled by `mask`.

    Below capacity the water takes `DISSOLVE` of the shortfall from the ground; above
    it, it drops `DEPOSIT` of the excess. Where the mask is 0 nothing is exchanged.
    """
    spare = capacity - load
    moved = np.where(spare > 0.0, DISSOLVE * spare, DEPOSIT * spare) * mask
    return -moved, load + moved


def hydraulic(
    heights: np.ndarray, cell_m: float, mask: np.ndarray, options: ErosionOptions
) -> Eroded:
    """`heights` after `options.steps` of rain, flow, cut and fill; see the module's notes."""
    dt = TIME_SHARE * float(np.sqrt(cell_m / GRAVITY))
    ground = np.array(heights, dtype=np.float64)
    water, load = np.zeros(ground.shape), np.zeros(ground.shape)
    flux = np.zeros((4, *ground.shape))
    passed = np.zeros(ground.shape)
    falling = rain(ground.shape, options.seed)
    for _ in range(options.steps):
        # Step 1: rain, then the pipes move water for one time step.
        water = water + falling
        flux = outflow(flux, ground + water, water, cell_m)
        after = np.maximum(water + dt * (inflow(flux) - flux.sum(axis=0)) / (cell_m * cell_m), 0.0)
        depth = 0.5 * (water + after)
        speed = velocity(flux, depth, cell_m)
        pace = np.hypot(*speed)
        passed += depth * pace
        # Step 2: the flow's carrying capacity, then soil picked up or dropped.
        slope = np.maximum(tilt(ground, cell_m), MIN_TILT)
        wet = np.minimum(depth / DEPTH_FULL_M, 1.0)
        capacity = CAPACITY * options.strength * slope * pace * wet
        change, load = exchange(load, capacity, mask)
        ground = ground + change
        # Step 3: the load travels with the water; some water evaporates.
        load = carried(load, speed, dt / cell_m)
        water = after * (1.0 - EVAPORATION)
    return Eroded(ground, flow_share(passed))


def flow_share(passed: np.ndarray) -> np.ndarray:
    """0..1 of the water that ran through each cell, on a log scale from median to most."""
    floor = max(float(np.median(passed)), 1e-12)
    top = max(float(passed.max()), floor * (1.0 + 1e-9))
    return np.asarray(
        np.clip(np.log(np.maximum(passed, floor) / floor) / np.log(top / floor), 0, 1)
    )


def thermal(heights: np.ndarray, cell_m: float, mask: np.ndarray, steps: int) -> np.ndarray:
    """`heights` after `steps` of slumping: soil above the talus slope slides downhill.

    Each step, a cell steeper than `TALUS` towards a neighbour gives it
    `THERMAL_RATE` of the excess (shared over the four neighbours); cells and
    neighbours move by their own `mask`, so a masked cell neither gives nor takes.
    """
    ground = np.array(heights, dtype=np.float64)
    for _ in range(steps):
        change = np.zeros(ground.shape)
        for step in SHIFTS:
            excess = ground - shifted(ground, step) - TALUS * cell_m
            # A positive excess leaves this cell; the neighbour's view of the same
            # pair (negative there) brings it in, so soil is kept where masks agree.
            back = shifted(ground, step) - ground - TALUS * cell_m
            change -= 0.25 * THERMAL_RATE * np.maximum(excess, 0.0)
            change += 0.25 * THERMAL_RATE * np.maximum(back, 0.0)
        ground = ground + change * mask
    return ground


def erode(
    heights: np.ndarray, cell_m: float, mask: np.ndarray, options: ErosionOptions | None = None
) -> Eroded:
    """`heights` (rows, cols; metres; `cell_m` apart) eroded where `mask` allows.

    The change is clamped to `options.max_cut_m * options.strength` either way and
    scaled by `mask` once more, so it is exactly zero where the mask is. Strength 0
    returns the heights unchanged with no flow. Raises ValueError for a mask of
    another shape or a cell size that is not positive.
    """
    options = options or ErosionOptions()
    base = np.asarray(heights, dtype=np.float64)
    if mask.shape != base.shape or cell_m <= 0.0:
        raise ValueError("erosion needs a mask shaped like the heights and a positive cell size")
    if options.strength <= 0.0 or options.steps <= 0:
        return Eroded(base.copy(), np.zeros(base.shape))
    wet = hydraulic(base, cell_m, mask, options)
    slumped = thermal(wet.heights, cell_m, mask, options.thermal_steps)
    limit = options.max_cut_m * options.strength
    change = np.clip(slumped - base, -limit, limit) * mask
    return Eroded(base + change, wet.flow)
