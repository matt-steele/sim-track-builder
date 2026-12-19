"""The props' fixed settings: chunking, overhead clearance and contact shadows (T-57, T-60).

These were the `contactShadow`, `chunkM` and `overheadM` keys of the placement rules file
(`placement.json`), which went with the rules when the editor's Decor list became the only
source of placement (T-273). Named values here, so nothing else holds a bare number.
"""

from __future__ import annotations

from dataclasses import dataclass

CHUNK_M = 400.0
"""Length along the track of one merged props chunk, metres."""
OVERHEAD_M = 4.5
"""Least height a prop must keep over a keep-out surface (FIA Appendix O art. 10), metres."""


@dataclass(frozen=True)
class ShadowRule:
    """Soft contact shadows on the ground under each prop (T-60).

    `contact_m`: model parts up to this height count as touching the ground. The
    shadow reaches `margin_ratio` of the contact's shorter side past it, clamped to
    `min_margin_m`..`max_margin_m`; it floats `lift_m` over the probed ground, with
    vertices at most `step_m` apart. `material` is the catalogue material it draws with.
    """

    material: str
    contact_m: float
    margin_ratio: float
    min_margin_m: float
    max_margin_m: float
    lift_m: float
    step_m: float


CONTACT_SHADOW = ShadowRule("prop_contact_shadow", 0.5, 0.5, 0.15, 0.8, 0.04, 2.0)
"""The contact shadow every prop gets."""
