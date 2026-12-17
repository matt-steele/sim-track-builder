"""The service roads in the build: spurs to the marshal posts, verges, report (T-84, T-85; FR-25)."""

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.build.dressing import MARSHAL_RULE, marshal_posts
from stb_plus.build.export_notes import service_note
from stb_plus.build.scatter_terrain import service_verges
from stb_plus.props import Footprint, PlacedProp, Placement
from stb_plus.service import SETTINGS, ServiceBuild
from test_build_props import _plan


def test_marshal_posts_take_each_posts_point_and_reach(tmp_path):
    plan = _plan(tmp_path)
    feet = (Footprint(-1.0, 1.0, -2.0, 2.0),)
    post = PlacedProp(MARSHAL_RULE, "marshal_post", np.array([3.0, 1.0, 4.0]), 0.0, 0.0, feet=feet)
    cone = PlacedProp("cone", "cone", np.array([9.0, 1.0, 9.0]), 0.0, 0.0)
    props = replace(plan.props, placement=Placement([post, cone]))
    posts = marshal_posts(props)
    assert posts.points == pytest.approx(np.array([[3.0, 4.0]]))
    assert posts.reach_m == pytest.approx([np.hypot(1.0, 2.0)])
    empty = marshal_posts(replace(plan.props, placement=Placement()))
    assert empty.points.shape == (0, 2)


def test_service_verges_and_the_report_note(tmp_path):
    plan = _plan(tmp_path)
    assert service_verges(replace(plan, service=None)) is None
    assert service_verges(replace(plan, service=ServiceBuild((), (), ()))) is None
    line = np.array([[0.0, 0.0], [2.0, 0.0], [4.0, 0.0]])
    spur = np.array([[2.0, 1.0], [2.0, 3.0]])
    service = ServiceBuild((line, spur), (), (), spurs=1, skipped_spurs=2)
    verges = service_verges(replace(plan, service=service))
    assert verges is not None
    assert verges.points.shape == (5, 2)
    assert verges.half_widths_m == pytest.approx(
        [SETTINGS.width_m / 2.0] * 3 + [SETTINGS.spur_width_m / 2.0] * 2
    )
    note = service_note(replace(plan, service=service))
    assert note["pieces"] == 2
    assert note["spurs"] == 1
    assert note["postsWithoutSpur"] == 2
    assert service_note(replace(plan, service=None)) == {}
