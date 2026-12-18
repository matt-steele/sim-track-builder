"""The load field: how hard the cars pull at each place on the lap, the input of the rubber.

A `LoadField` is the signed g the cars pull along the racing line, by distance along
the lap: lateral (positive turning left), longitudinal (negative braking) and speed.
`wear_track` estimates one from the AI line (v squared times curvature, v dv/ds). The
authoring tool's own per-point g-load export (ticket T-113) builds the same field and
passes it to `road_wear`, replacing the estimate without touching the wear layers.

`brake_zone` turns braking g into where rubber goes down: drivers brake at slightly
different places, so the rubber is a gradient along the road, darkest at the most
common braking point of the most common line.
"""

from __future__ import annotations

from dataclasses import dataclass, replace
from typing import TYPE_CHECKING, Any

import numpy as np

if TYPE_CHECKING:
    from stb_plus.build.wear_track import WearTrack
    from stb_plus.core import AiLine

SMOOTH_WINDOW_M = 30.0
"""Metres of lap the measured lateral and longitudinal g are averaged over (as the estimate)."""
BRAKE_SPREAD_M = 8.0
"""Spread (standard deviation, metres) of where drivers start and end their braking."""
RESAMPLE_M = 1.0
"""Spacing the lap is resampled to before smoothing."""
BRAKE_REF_SPEED = 60.0
"""Speed (m/s) at which braking g counts in full: rubber follows the power braking sheds,
g times speed, so the onset of a braking zone (fastest) lays the most."""
KERNEL_SIGMAS = 3.0
"""Half length of the smoothing kernel, in spreads."""


@dataclass(frozen=True)
class LoadField:
    """Per point of the lap: distance `s` (rising, metres), signed g and speed (m/s).

    `lateral_g` is positive turning left; `longitudinal_g` is negative braking.
    `positions` (n, 3), when given, are where each point lies in the kn5 frame: the
    wear then reads each road row's loads from the nearest point (in 3D, tie-broken by
    place on the lap), because `s` is then distance along the racing line, which is not
    the centreline's distance.
    """

    s: np.ndarray
    lateral_g: np.ndarray
    longitudinal_g: np.ndarray
    speed: np.ndarray
    positions: np.ndarray | None = None

    def __post_init__(self) -> None:
        """Refuse a field with fewer than two points or arrays of different lengths."""
        sizes = {len(self.s), len(self.lateral_g), len(self.longitudinal_g), len(self.speed)}
        if len(sizes) != 1 or len(self.s) < 2:
            raise ValueError("a load field needs two or more points, all arrays the same length")


@dataclass(frozen=True)
class Drive:
    """How the road is driven: the racing `line` and, if known, the measured `loads`.

    Without `loads` they are estimated from the line (`wear_track`).
    """

    line: AiLine | None
    loads: LoadField | None = None


def as_drive(drive: AiLine | Drive | None) -> Drive:
    """`drive` as a `Drive`: a bare racing line (or None) has no measured loads."""
    return drive if isinstance(drive, Drive) else Drive(drive)


def with_loads(track: WearTrack, field: LoadField, nearest: np.ndarray | None = None) -> WearTrack:
    """`track` with its estimated loads replaced by `field`.

    `nearest` is the index of the field point nearest each road row (see
    `LoadField.positions`); without it the field is read at each row's distance `s`.
    """
    period = track.lap_m if track.lap_m > 0 else None

    def read(values: np.ndarray) -> np.ndarray:
        if nearest is not None:
            return np.asarray(values[nearest])
        return np.asarray(np.interp(track.s, field.s, values, period=period))

    lateral, longitudinal = read(field.lateral_g), read(field.longitudinal_g)
    braking = np.maximum(-longitudinal, 0.0)
    speed = np.maximum(read(field.speed), 0.0)
    return replace(
        track,
        cornering_g=np.abs(lateral),
        turn=np.sign(lateral),
        braking_g=braking,
        accel_g=np.maximum(longitudinal, 0.0),
        speed=speed,
        brake_zone=brake_zone(track.s, braking * speed / BRAKE_REF_SPEED, track.lap_m),
    )


def brake_zone(s: np.ndarray, braking: np.ndarray, lap_m: float) -> np.ndarray:
    """Braking g at each distance `s`, blurred by the spread of braking points."""
    # Step 1: the lap on an even grid, padded so the blur wraps on a lap.
    grid = np.arange(float(s[0]), float(s[-1]) + RESAMPLE_M, RESAMPLE_M)
    values = np.interp(grid, s, braking)
    pad = int(KERNEL_SIGMAS * BRAKE_SPREAD_M / RESAMPLE_M)
    if lap_m > 0:
        ahead = np.interp(grid[:pad] + lap_m, s, braking, period=lap_m)
        behind = np.interp(grid[-pad:] - lap_m, s, braking, period=lap_m)
        padded = np.r_[behind, values, ahead]
    else:
        padded = np.r_[np.full(pad, values[0]), values, np.full(pad, values[-1])]
    # Step 2: a Gaussian blur, read back at the original distances.
    reach = np.arange(-pad, pad + 1) * RESAMPLE_M
    kernel = np.exp(-0.5 * (reach / BRAKE_SPREAD_M) ** 2)
    blurred = np.convolve(padded, kernel / kernel.sum(), mode="same")[pad:-pad]
    return np.asarray(np.interp(s, grid, blurred))


def racing_loads(document: dict[str, Any]) -> LoadField | None:
    """The document's measured g-loads (`racingLine`, schema 0.1.4), or None without them.

    Point i lies `i * spacingM` along the racing line from the start line (the line is a
    little shorter than the centreline, so `positionsM` locate each point on the road).
    `lateralG` is positive towards each centreline sample's left, `longitudinalG` is
    negative braking. Both are averaged over `SMOOTH_WINDOW_M`, as the estimate is.
    """
    line = document.get("racingLine")
    if not line or int(line.get("count", 0)) < 2:
        return None
    count = int(line["count"])
    window = max(1, round(SMOOTH_WINDOW_M / float(line["spacingM"])))
    closed = bool(line.get("closed", True))
    return LoadField(
        np.arange(count, dtype=np.float64) * float(line["spacingM"]),
        smooth(_scene_precision(line["lateralG"]), window, closed),
        smooth(_scene_precision(line["longitudinalG"]), window, closed),
        _scene_precision(line["speedMs"]),
        _scene_precision(line["positionsM"]).reshape(count, 3),
    )


def _scene_precision(values: Any) -> np.ndarray:
    """`values` rounded to float32, as the scene's curve attributes hold them, in float64.

    The Blender build reads the racing line back from the scene (`blender/wear_inputs`);
    rounding the document's values the same way gives both builds the same rubber.
    """
    return np.asarray(values, dtype=np.float32).astype(np.float64)


def smooth(values: np.ndarray, window: int, closed: bool) -> np.ndarray:
    """`values` averaged over `window` points, centred (wrapping on a lap).

    An even window would centre half a point off, so it widens by one to the next odd count.
    """
    if window <= 1:
        return values
    window |= 1
    padded = np.pad(values, window // 2, mode="wrap" if closed else "edge")
    return np.asarray(np.convolve(padded, np.ones(window) / window, mode="valid"))
