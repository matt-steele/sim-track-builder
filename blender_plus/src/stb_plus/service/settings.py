"""Service road sizes and limits, in one place (TRACKSIDE.md section 3; FIA Appendix O).

Real circuits run a single-lane service road round the outside of the lap behind the
barriers, for recovery trucks, marshals and medical cars; it links the marshal posts
and the gates, each post by a short access spur. Every value here is a tuning value,
reversible in this file.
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
        lift_m: height of the road above the highest ground under its footprint
            (above the ground at their own spot, for the two edge vertices).
        skirt_m: width of the skirt beyond each edge, carrying the road down.
        sink_m: depth of the skirt's outer edge below the ground.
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
        spur_width_m: paved width of an access spur out to a marshal post.
        spur_max_m: longest spur; a post farther from the service road gets none.
        spur_gap_m: gap between a post's footprint and the end of its spur.
        spur_clear_m: free ground kept on each side of a spur (no prop, wall or
            other surface closer).
        spur_tries: service road points tried per post, nearest first.
        spur_try_gap_m: least distance between two tried service road points.
        spur_overlap_m: how far a spur runs in under the service road's edge, so
            the two meet without a gap.
        spur_tuck_m: how far a spur's last row sinks below the ground, so it lies
            under the service road's surface and the overlap strip cannot z-fight.
        spur_step_m: spacing of the samples that find where a spur meets the road.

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
    skirt_m: float = 0.6
    sink_m: float = 0.06
    footprint_m: float = 0.2
    max_grade: float = 0.25
    max_slope: float = 0.45
    min_turn: float = 0.5
    bridge_m: float = 16.0
    min_piece_m: float = 60.0
    chunk_m: float = 30.0
    mesh_chunks: int = 4
    spur_width_m: float = 3.0
    spur_max_m: float = 60.0
    spur_gap_m: float = 0.4
    spur_clear_m: float = 0.5
    spur_tries: int = 6
    spur_try_gap_m: float = 6.0
    spur_overlap_m: float = 0.15
    spur_tuck_m: float = 0.05
    spur_step_m: float = 0.1


SETTINGS = ServiceSettings()
"""The settings every build uses."""
