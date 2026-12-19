"""Checks and notes the export adds from the dressing: problems, warnings and the service roads.

Kept apart from `export` so that module stays a readable sequence of steps.
"""

from __future__ import annotations

from typing import Any

from stb_plus.build.physics import PhysicsMesh
from stb_plus.build.plan import BuildPlan
from stb_plus.build.road_cover import kept_road_notes
from stb_plus.build.scatter_site import scatter_site


def build_problems(plan: BuildPlan, meshes: list[PhysicsMesh]) -> list[str]:
    """The edges', scatter's, props' and service roads' own checks; empty when all pass.

    The service roads are probed against a fresh view of the physics `meshes`, since
    the dressing's own keep-out holds the roads themselves.
    """
    problems = plan.edges.problems() if plan.edges else []
    problems += plan.scatter.problems() if plan.scatter else []
    if plan.service is not None:
        site = scatter_site(plan.grid, meshes)
        problems += plan.service.problems(site.ground, site.keepout)
    return problems + (plan.props.problems() if plan.props else [])


def build_warnings(plan: BuildPlan, meshes: list[PhysicsMesh], hidden: frozenset[str]) -> list[str]:
    """What the export left as the editor drew it: road no polished road covers, kerbs kept."""
    warnings = kept_road_notes(meshes, hidden) + (plan.props.warnings() if plan.props else [])
    return warnings + (plan.edges.warnings() if plan.edges else [])


def service_note(plan: BuildPlan) -> dict[str, Any]:
    """The plan's service roads for the report: pieces, meshes, length and spurs; empty without.

    `spurs` counts the access spurs to marshal posts (also among the pieces), and
    `postsWithoutSpur` the posts that got none (inside the lap, at the road already,
    or with no free way to it).
    """
    if plan.service is None:
        return {}
    service = plan.service
    return {
        "pieces": len(service.lines),
        "meshes": len(service.roads),
        "lengthM": round(service.length_m, 1),
        "spurs": service.spurs,
        "postsWithoutSpur": service.skipped_spurs,
    }
