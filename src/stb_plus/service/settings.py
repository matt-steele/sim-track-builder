"""Service road sizes and limits, in one place (TRACKSIDE.md section 3; FIA Appendix O).

Real circuits run a single-lane service road round the outside of the lap behind the
barriers, for recovery trucks, marshals and medical cars; it links the marshal posts
and the gates. Every value here is a tuning value, reversible in this file.
"""

from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class ServiceSettings:
    """How a service road is routed and laid.

    Attributes:
        width_m: paved width (single lane: 3.5 to 4 m on real circuits).
        clear_m: free ground kept on each side of the road (no wall, barrier or
            other surface closer).
        min_offset_m: least distance from the road edge to the service road's centre.
        max_offset_m: greatest such distance; farther than this the road stops.
        search_step_m: spacing of the samples searched outward from the road edge.
        smooth_m: half-width of the windows that smooth the offset along the lap.
        step_m: spacing of the road's cross-sections along its length.
        columns: cross-section vertices across the road (odd: one on the centre).
        lift_m: height of the road above the highest ground under its footprint.
        footprint_m: spacing of the ground samples under the road when lifting it.
        max_grade: steepest rise along the road (rise over run).
        max_slope: steepest ground (rise over run, any direction) under the road and
            its clearance; with `footprint_m` it bounds how far the lift can reach.
        min_turn: least dot product between the road's and the track's direction;
            below it the offset line has folded (inside a bend) and the road stops.
        bridge_m: longest stretch that only fails the grade or turn test and is laid
            anyway (one steep ground triangle should not cut the road in two).
        min_piece_m: shortest piece of road kept.
        chunk_m: longest chart along the road (one chart per chunk in the atlas).
        mesh_chunks: chunks merged into one mesh (one draw call each).

    """

    width_m: float = 4.0
    clear_m: float = 2.0
    min_offset_m: float = 14.0
    max_offset_m: float = 70.0
    search_step_m: float = 1.0
    smooth_m: float = 40.0
    step_m: float = 2.0
    columns: int = 5
    lift_m: float = 0.04
    footprint_m: float = 0.35
    max_grade: float = 0.25
    max_slope: float = 0.45
    min_turn: float = 0.5
    bridge_m: float = 16.0
    min_piece_m: float = 60.0
    chunk_m: float = 30.0
    mesh_chunks: int = 4


SETTINGS = ServiceSettings()
"""The settings every build uses."""
