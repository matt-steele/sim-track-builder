"""Painted band schemes for paved run-off, and which one a track gets (T-83).

Real circuits paint the asphalt run-off behind their kerbs in a few recognisable
schemes (TRACKSIDE.md, section 3): a single green strip (Bahrain, Abu Dhabi,
Barcelona, the default here) or Paul Ricard's abrasive "Blue Lines": blue right
behind the kerb, then red, the rougher surface, farther out. The editor has no field
for it, so a track picks its scheme with a tag (`meta.details.tags`), as it picks its
scatter region; a track with no such tag keeps the green.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass

from stb_plus.runoff.style import GREEN_BAND, PaintBand, Stripe

BLUE = "runoff_paint_blue"
"""Catalogue recipe of the blue paint."""
RED = "runoff_paint_red"
"""Catalogue recipe of the red paint."""

BLUE_RED_BAND = PaintBand(
    (Stripe(BLUE, 3.0), Stripe(RED, 1.0), Stripe(BLUE, 1.0), Stripe(RED, 3.0)),
    edge_m=0.12,
    wear=0.3,
    wear_m=3.0,
)
"""Paul Ricard style: 3 m of blue behind the kerb, a red and a blue stripe, then 3 m of red.

Blue first, red (the higher-friction surface) where a car that has run wide needs to
slow; 8 m in all. Paint wears a little less than the green: abrasive coatings are
rolled in, not sprayed.
"""


@dataclass(frozen=True)
class BandScheme:
    """A named painted band and the track tags that pick it."""

    name: str
    band: PaintBand
    tags: tuple[str, ...]


DEFAULT_SCHEME = BandScheme("green", GREEN_BAND, ("green-runoff",))
"""What a track without a scheme tag gets."""
SCHEMES = (
    DEFAULT_SCHEME,
    BandScheme("blue_red", BLUE_RED_BAND, ("blue-red-runoff", "paul-ricard", "ricard")),
)
"""Every scheme, in the order a track's tags are tried."""


def scheme_for(tags: Iterable[str]) -> BandScheme:
    """The first scheme (in `SCHEMES` order) one of `tags` names, case ignored; else the default."""
    wanted = {tag.strip().lower() for tag in tags}
    return next((s for s in SCHEMES if wanted & set(s.tags)), DEFAULT_SCHEME)
