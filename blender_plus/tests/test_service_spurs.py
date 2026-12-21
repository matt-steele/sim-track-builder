"""Access spurs from the service road out to the marshal posts (T-85; FR-25, FR-22).

TRACKSIDE.md section 3: the service road links the marshal posts.
"""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.scatter import GroundProbe
from stb_plus.service import SETTINGS, Posts, ServiceBuild, SpurSite, with_spurs
from stb_plus.service.ribbon import cross_sections
from stb_plus.service.spurs import (
    candidates,
    post_spur,
    spur_free,
    spur_plan,
    spurs,
    try_spur,
    tucked,
)

ROAD = np.stack([np.linspace(-50.0, 50.0, 51), np.full(51, 20.0)], axis=1)
"""A straight service road along z = 20, points every 2 m."""
DENSE = np.stack([np.linspace(-50.0, 50.0, 1001), np.full(1001, 20.0)], axis=1)
"""The same road, points every 0.1 m (as `spurs` resamples it)."""
POST = np.array([0.0, 5.0])
"""A marshal post 15 m in front of the road."""


def _sheet(half: float, y: float = 0.0, tilt_z: float = 0.0) -> np.ndarray:
    """Two triangles of a square round the origin, y = y + tilt_z * z."""
    corners = [[-half, -half], [half, -half], [half, half], [-half, half]]
    p = np.array([[x, y + tilt_z * z, z] for x, z in corners])
    return np.array([[p[0], p[2], p[1]], [p[0], p[3], p[2]]])


def _site(occupied=None, keepout=None, ground=None) -> SpurSite:
    return SpurSite(
        GroundProbe(ground if ground is not None else _sheet(200.0)),
        GroundProbe(keepout if keepout is not None else np.zeros((0, 3, 3))),
        np.zeros((0, 2)),
        np.zeros((0, 2)) if occupied is None else occupied,
    )


def _service() -> ServiceBuild:
    section = cross_sections(ROAD, GroundProbe(_sheet(200.0)), SETTINGS)
    return ServiceBuild((ROAD,), (section,), ())


def test_candidates_are_nearest_first_spread_and_within_reach():
    chosen = candidates(ROAD, POST, 1.0, SETTINGS)
    assert len(chosen) == SETTINGS.spur_tries
    assert np.allclose(chosen[0], [0.0, 20.0])
    for i, a in enumerate(chosen):
        for b in chosen[:i]:
            assert np.linalg.norm(a - b) >= SETTINGS.spur_try_gap_m
    assert candidates(ROAD, np.array([0.0, -500.0]), 1.0, SETTINGS) == []


def test_spur_plan_runs_each_column_in_under_the_road_edge():
    start = POST + np.array([0.0, 2.0])
    plan = spur_plan(DENSE, start, np.array([0.0, 1.0]), SETTINGS)
    assert plan is not None
    assert plan.shape[1] == SETTINGS.columns + 2
    end = 20.0 - SETTINGS.width_m / 2.0 + SETTINGS.spur_overlap_m
    assert plan[-1, :, 1] == pytest.approx(np.full(plan.shape[1], end), abs=SETTINGS.spur_step_m)
    assert plan[0, :, 1] == pytest.approx(np.full(plan.shape[1], start[1]))
    width = np.linalg.norm(plan[0, -2] - plan[0, 1])
    assert width == pytest.approx(SETTINGS.spur_width_m)
    # Away from the road, or already at it: no spur.
    assert spur_plan(DENSE, start, np.array([0.0, -1.0]), SETTINGS) is None
    assert spur_plan(DENSE, np.array([0.0, 18.5]), np.array([0.0, 1.0]), SETTINGS) is None


def test_spur_free_keeps_off_props_keepout_and_steep_ground_but_not_its_post():
    start = POST + np.array([0.0, 2.0])
    plan = spur_plan(DENSE, start, np.array([0.0, 1.0]), SETTINGS)
    post = (POST, 1.5)
    own = POST + np.array([[0.5, 0.5], [-1.0, 1.0]])
    assert spur_free(plan, post, _site(occupied=own), SETTINGS)
    cone = np.array([[1.5, 12.0]])
    assert not spur_free(plan, post, _site(occupied=cone), SETTINGS)
    run_off = _sheet(3.0) + np.array([0.0, 0.0, 12.0])
    assert not spur_free(plan, post, _site(keepout=run_off), SETTINGS)
    cliff = _sheet(200.0, tilt_z=1.0)
    assert not spur_free(plan, post, _site(ground=cliff), SETTINGS)


def test_try_spur_lays_a_spur_and_refuses_a_steep_climb():
    spur = try_spur(ROAD, (POST, 1.5, np.array([0.0, 20.0])), _site(), SETTINGS)
    assert spur is not None
    assert spur.section.shape == (*spur.line.shape[:1], SETTINGS.columns + 2, 3)
    gap = spur.section[:-1, 1:-1, 1]
    assert gap.min() == pytest.approx(SETTINGS.lift_m)
    # The last row sinks under the service road's surface (no coplanar overlap strip).
    assert spur.section[-1, 1:-1, 1].max() == pytest.approx(-SETTINGS.spur_tuck_m)
    # A 30% grade (the slope limit allows it, the grade limit does not).
    steep = replace(SETTINGS, max_slope=1.0)
    ramp = _site(ground=_sheet(200.0, tilt_z=0.3))
    assert try_spur(ROAD, (POST, 1.5, np.array([0.0, 20.0])), ramp, steep) is None
    # No ground: no spur.
    hole = _site(ground=_sheet(1.0))
    assert try_spur(ROAD, (POST, 1.5, np.array([0.0, 20.0])), hole, steep) is None
    assert post_spur(ROAD, (POST, 1.5), hole, SETTINGS) is None


def test_spurs_count_the_posts_without_one():
    posts = Posts(np.array([POST, [0.0, -200.0]]), np.array([1.5, 1.5]))
    found, skipped = spurs((ROAD,), posts, _site(), SETTINGS)
    assert len(found) == 1
    assert skipped == 1
    assert spurs((), posts, _site(), SETTINGS) == ([], 2)


def test_with_spurs_appends_pieces_meshes_and_narrower_half_widths():
    service = _service()
    posts = Posts(np.array([POST]), np.array([1.5]))
    out = with_spurs(service, posts, _site())
    assert out.spurs == 1
    assert out.skipped_spurs == 0
    assert len(out.lines) == len(out.sections) == 2
    assert [r.name for r in out.roads] == ["polish_service_000"]
    half = out.half_widths
    assert len(half) == len(out.centre.points)
    assert half[: len(ROAD)] == pytest.approx(np.full(len(ROAD), SETTINGS.width_m / 2.0))
    assert half[len(ROAD) :] == pytest.approx(
        np.full(len(half) - len(ROAD), SETTINGS.spur_width_m / 2.0)
    )
    assert out.length_m > service.length_m
    # The spur stands on the ground with skirts sunk, as the check wants.
    ground = GroundProbe(_sheet(200.0))
    assert out.problems(ground, GroundProbe(np.zeros((0, 3, 3)))) == []
    assert ServiceBuild((), (), ()).half_widths.shape == (0,)


def test_tucked_sinks_only_the_last_rows_road_vertices():
    section = np.zeros((3, SETTINGS.columns + 2, 3))
    section[..., 1] = SETTINGS.lift_m
    out = tucked(section, SETTINGS)
    assert (out[:-1] == section[:-1]).all()
    assert (out[-1, [0, -1]] == section[-1, [0, -1]]).all()
    assert out[-1, 1:-1, 1] == pytest.approx(-SETTINGS.spur_tuck_m)
    assert section[-1, 1, 1] == SETTINGS.lift_m
