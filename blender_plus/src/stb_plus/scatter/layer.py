"""The placement layer: where every instance stands, shared by the kn5 and `.stbg` writers.

Placement runs once per build. Its result, the layer, is what both writers read: the kn5
writer merges each kind's instances into per-chunk meshes (`scatter.run`), and the `.stbg`
handoff writes each kind's transforms as one `STBP` placements file plus the grass maps
(`scatter.handoff`), so the two outputs can never disagree about where a rock or a
shrub is (STBG-FR-4). Positions are in the kn5 frame, which is the handoff's world frame.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass

import numpy as np

from stb_plus.scatter.grass_maps import GrassMaps
from stb_plus.scatter.place import Placement

TRANSFORM_FLOATS = 12
"""Floats in one transform: a 3x4 matrix in Godot `MultiMesh` order."""


@dataclass(frozen=True)
class InstanceSet:
    """The instances of one kind (a species of scatter), as placed.

    Attributes:
        placement: the rule, base points, yaw, scale, variant and chunk of every instance.

    """

    placement: Placement

    @property
    def kind(self) -> str:
        """The rule's kind: the species name both writers use."""
        return self.placement.rule.kind

    @property
    def count(self) -> int:
        """How many instances there are."""
        return len(self.placement.positions)

    def transforms(self) -> np.ndarray:
        """(n, 12) float64 world transforms, one 3x4 matrix per instance.

        Each row is `bx.x, by.x, bz.x, o.x, bx.y, by.y, bz.y, o.y, bx.z, by.z, bz.z, o.z`: the
        yaw about +y and the uniform scale as the basis, the base point as the origin. A
        shape's vertices transformed by it land where the kn5's merged mesh puts them.
        """
        cos, sin = np.cos(self.placement.yaw), np.sin(self.placement.yaw)
        scale = self.placement.scale
        out = np.zeros((self.count, TRANSFORM_FLOATS), dtype=np.float64)
        # Row 0: the x row of the turn about +y, then the origin x; row 2 likewise for z.
        out[:, 0], out[:, 2], out[:, 3] = cos * scale, -sin * scale, self.placement.positions[:, 0]
        out[:, 5], out[:, 7] = scale, self.placement.positions[:, 1]
        out[:, 8], out[:, 10], out[:, 11] = sin * scale, cos * scale, self.placement.positions[:, 2]
        return out


@dataclass(frozen=True)
class PlacementLayer:
    """Every instance set of a build and the grass maps.

    Attributes:
        sets: one instance set per rule, in rule order (a kind with no instances is kept,
            empty, so the order and the species list never depend on the ground).
        grass: the grass density, height and colour maps; None when no rule is grass.

    """

    sets: tuple[InstanceSet, ...]
    grass: GrassMaps | None = None

    @property
    def counts(self) -> dict[str, int]:
        """Instances placed per kind."""
        return {instances.kind: instances.count for instances in self.sets}


def layer_of(placements: Iterable[Placement], grass: GrassMaps | None = None) -> PlacementLayer:
    """The layer holding `placements` (one per rule) and the grass maps `grass`."""
    return PlacementLayer(tuple(InstanceSet(placement) for placement in placements), grass)
