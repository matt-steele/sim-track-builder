"""The editor's decor items as ground the scatter keeps clear of (T-274).

Decor is placed in the editor (grandstands, boards, posts, poles, ...); the contract's
`decor` array lists every item with its centre, turn and size. Scatter (rocks, shrubs,
trees) is random and only needs some ground, so it treats each item's footprint like a
wall: plan points over the rectangle, which the scatter keeps clear of. Props this stage
still places itself join the same obstacles (`dressing.track_dressing`), so a decor item
and a placed prop are kept clear of alike.
"""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

import numpy as np

from stb_plus.props.decor_footprint import DECOR_SAMPLE_M, footprint_points  # noqa: F401


def decor_points(document: Mapping[str, Any]) -> np.ndarray:
    """(n, 2) plan points over every decor item's footprint; none for a track without any."""
    items = document.get("decor", [])
    if not items:
        return np.zeros((0, 2))
    return np.concatenate([footprint_points(item) for item in items])
