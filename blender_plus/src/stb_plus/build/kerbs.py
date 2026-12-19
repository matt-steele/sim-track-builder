"""Shipped kerbs: the kerb node group's meshes read back, cut into strips and checked.

The `.blend`'s kerb group (`STB Kerb`) builds each kerb as one grid,
station by column: the shared road-edge column first, the outer edge, then the skirt
under it. It lays every column but the first on the KERB physics, stepping a vertex
with nothing under it towards the road edge as road edges do, and marks the vertices
it could not lay or found only by stepping in. Here, without Blender, each read-back
grid is cut into strips of at most `EDGE_CHUNK_M` (faces up on both sides) and checked:
every vertex found the physics, and every top quad's centre is within the tolerance of
it (FR-5, 1 cm), as before the generator moved into the group.

The kerb draws with `polish_kerb` (`edge_look`), whose diffuse is the editor's own kerb
texture worn and marked with rubber (`kerb_composite`). Its UVs count texture repeats,
u across from the road edge and v along the lap, so the red and white blocks keep
their length round bends.
"""

from __future__ import annotations

from dataclasses import dataclass

import numpy as np

from stb_plus.build.conform import heights_under, within_tolerance
from stb_plus.build.edge_mesh import EdgeMesh, MeshName, strip_meshes
from stb_plus.build.kerb_frames import KERB_MATERIAL, KerbFrame, KerbPlan
from stb_plus.core import SurfaceIndex


@dataclass(frozen=True)
class KerbReport:
    """How the kerbs fit the physics: worst gap, misses, and vertices moved in or narrowed."""

    kerbs: int
    skipped: int
    after_max_m: float
    misses: int
    pulled_in: int
    narrowed: int
    tolerance_m: float
    unread: int = 0
    """Planned kerbs the scene did not build (no read-back): a fault, not an empty stretch."""
    kept: tuple[tuple[str, float], ...] = ()
    """(element, gap) of each built kerb left out because its top sits further than the
    tolerance off its physics: a shape the kerb group cannot follow, such as ribs. The
    editor's own kerb keeps drawing there (Matt's rule, 19 Dec 2026), so it is a warning."""

    @property
    def passed(self) -> bool:
        """True when every planned kerb was built, found the physics and is within tolerance."""
        return (
            self.unread == 0
            and self.misses == 0
            and within_tolerance(self.after_max_m, self.tolerance_m)
        )

    def warnings(self) -> list[str]:
        """One sentence per kerb left to the editor's own."""
        return [
            f"kerb {element} keeps the editor's kerb: the polished kerb would sit {gap:.3f} m "
            f"off its physics (ribs or a shape it cannot follow), over the "
            f"{self.tolerance_m:g} m tolerance"
            for element, gap in self.kept
        ]


@dataclass(frozen=True)
class KerbRead:
    """One kerb as the group built it (kn5 frame): its grid, UVs and the vertices it missed.

    `points` is (stations, columns + 1, 3) with the skirt last and `uvs` (stations,
    columns + 1, 2) in texture repeats; `missed` and `pulled` count vertices with no
    physics under them and vertices that found it only by stepping in.
    """

    element: str
    points: np.ndarray
    uvs: np.ndarray
    missed: int
    pulled: int


def kerb_meshes(frame: KerbFrame, read: KerbRead) -> list[EdgeMesh]:
    """One read-back kerb as strips of at most `EDGE_CHUNK_M`, faces up on either side."""
    grid = (read.points, read.uvs)
    if frame.side == "right":
        grid = (read.points[:, ::-1], read.uvs[:, ::-1])
    return strip_meshes(MeshName("kerb", frame.element), KERB_MATERIAL, grid, frame.s)


def fit_kerbs(
    plan: KerbPlan, reads: list[KerbRead], surface: SurfaceIndex
) -> tuple[list[EdgeMesh], KerbReport]:
    """The shipped meshes of every read-back kerb and the report of how they fit the physics.

    `reads` holds one entry per frame that the scene built, matched by element id; a
    document kerb with no frame (an empty stretch) or no read is counted as skipped, and
    a frame with no read as unread, which fails the report.
    """
    by_element = {read.element: read for read in reads}
    meshes: list[EdgeMesh] = []
    kept: list[tuple[str, float]] = []
    worst, misses, pulled, narrowed = 0.0, 0, 0, 0
    for frame in plan.frames:
        read = by_element.get(frame.element)
        if read is None:
            continue
        # The top's quads (the skirt left out) against the physics under them; a kerb
        # that cannot follow its physics is left out and the editor's kerb kept.
        gap = top_gap(read.points[:, :-1], surface)
        if not within_tolerance(gap, plan.tolerance_m):
            kept.append((frame.element, gap))
            continue
        meshes += kerb_meshes(frame, read)
        worst = max(worst, gap)
        misses, pulled = misses + read.missed, pulled + read.pulled
        narrowed += frame.narrowed
    built = sum(frame.element in by_element for frame in plan.frames)
    report = KerbReport(
        built, plan.kerbs - built, worst, misses, pulled, narrowed, plan.tolerance_m,
        len(plan.frames) - built, tuple(kept),
    )  # fmt: skip
    return meshes, report


def top_gap(points: np.ndarray, surface: SurfaceIndex) -> float:
    """Largest height gap between a top quad's centre and the surface under it."""
    centres = (points[:-1, :-1] + points[1:, :-1] + points[:-1, 1:] + points[1:, 1:]) / 4.0
    flat = centres.reshape(-1, 3)
    heights = heights_under(surface, flat)
    found = ~np.isnan(heights)
    return float(np.abs(flat[found, 1] - heights[found]).max(initial=0.0))
