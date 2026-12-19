"""Contact shadows under placed props, draped on the probed ground (T-60; FR-25, FR-13)."""

from dataclasses import replace

import numpy as np
import pytest

from props_oval import document as oval_document
from props_oval import oval_site, rows
from stb_plus.library import STRUCTURES_GROUP, build_gantry, build_model
from stb_plus.props import PlacedProp, build_props
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import variants
from stb_plus.props.settings import CONTACT_SHADOW
from stb_plus.props.shadows import (
    EDGE_UV,
    MIDDLE_UV,
    axis,
    contact_box,
    contact_shadows,
    contacts,
    decal,
    draped,
    unstretched,
)
from stb_plus.scatter import GroundProbe

RULE = CONTACT_SHADOW
SHADOW = RULE.material


def test_the_contact_box_is_the_plan_bounds_of_the_low_parts():
    pole = build_model("light_pole")
    box = contact_box(pole, RULE.contact_m)
    low, high = pole.bounds()
    assert box.max_x - box.min_x < high[0] - low[0]  # the arm up top is left out
    assert contact_box(pole, -1.0) is None


def test_contacts_clip_each_foot_so_the_gantry_gets_one_per_leg():
    gantry = build_gantry(20.0)
    legs = (Footprint(-10.9, -10.3, -0.3, 0.3), Footprint(10.3, 10.9, -0.3, 0.3))
    prop = PlacedProp("gantry", "start_gantry", np.zeros(3), 0.0, 0.0, 20.0, feet=legs)
    found = contacts(prop, gantry, RULE)
    assert len(found) == 2
    assert all(f.max_x - f.min_x <= 0.6 + 1e-9 for f in found)
    away = replace(prop, feet=(Footprint(50.0, 51.0, 0.0, 1.0),))
    assert contacts(away, gantry, RULE) == []
    assert contacts(replace(prop, feet=()), gantry, replace(RULE, contact_m=-1.0)) == []
    cone = contacts(PlacedProp("cone", "cone", np.zeros(3), 0.0, 0.0), build_model("cone"), RULE)
    assert len(cone) == 1


def test_a_stretched_prop_clips_its_feet_in_the_models_own_frame():
    stretched = PlacedProp("cone", "cone", np.zeros(3), 0.0, 0.0, scale=(2.0, 1.0, 2.0))
    foot = Footprint(-2.0, 2.0, -2.0, 2.0)
    assert unstretched(foot, stretched.scale) == Footprint(-1.0, 1.0, -1.0, 1.0)
    found = contacts(replace(stretched, feet=(foot,)), build_model("cone"), RULE)
    assert len(found) == 1


def test_a_decal_faces_up_with_soft_uvs_over_its_margin_only():
    coords, uvs = axis(-1.0, 1.0, 0.5, 0.8)
    assert coords[0] == -1.5
    assert coords[-1] == 1.5
    assert np.diff(coords[1:-1]).max() <= 0.8
    assert uvs[0] == EDGE_UV
    assert uvs[-1] == 1.0 - EDGE_UV
    assert set(uvs[1:-1]) == {MIDDLE_UV}
    mesh = decal(Footprint(-0.1, 0.1, -0.1, 0.1), RULE)
    corners = mesh.positions[mesh.triangles]
    normal = np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0])
    assert (normal[:, 1] > 0).all()
    # The margin is clamped: a 0.2 m contact still gets the minimum soft edge.
    assert mesh.positions[:, 0].max() == pytest.approx(0.1 + RULE.min_margin_m)
    big = decal(Footprint(-5.0, 5.0, -5.0, 5.0), RULE)
    assert big.positions[:, 0].max() == pytest.approx(5.0 + RULE.max_margin_m)


def test_draping_follows_the_ground_and_refuses_keep_out_or_no_ground():
    site = oval_site()
    mesh = decal(Footprint(-0.5, 0.5, -0.5, 0.5), RULE)
    moved = replace(mesh, positions=mesh.positions + np.array([0.0, 0.0, -150.0]))
    lifted = draped(moved, site, RULE.lift_m)
    np.testing.assert_allclose(lifted.positions[:, 1], RULE.lift_m)  # flat ground at 0
    on_road = replace(mesh, positions=mesh.positions + np.array([100.0, 0.0, -100.0]))
    assert draped(on_road, site, RULE.lift_m) is None
    nowhere = replace(site, ground=GroundProbe(np.zeros((0, 3, 3))))
    assert draped(moved, nowhere, RULE.lift_m) is None


def test_every_placed_prop_gets_a_shadow_that_the_output_check_passes():
    s, edges = rows()
    built = build_props(oval_document(), s, edges, oval_site())
    shadows = [m for m in built.meshes if m.material == SHADOW]
    assert shadows
    assert {m.group for m in shadows} <= {"polish_props", STRUCTURES_GROUP}
    assert built.problems() == []
    pieces, skipped = contact_shadows(built.placement.props, oval_site(), RULE)
    feet = sum(len(contacts(p, variants(p, {})[0], RULE)) for p in built.placement.props)
    assert len(pieces) + skipped == feet
    post = next(p for p in built.placement.props if p.rule == "marshalPost")
    on_road = [replace(post, position=np.array([100.0, 0.0, -100.0]))]
    assert contact_shadows(on_road, oval_site(), RULE)[1] > 0
