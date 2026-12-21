"""Energy diffusion layers on a metal barrier: parts, materials and planning (T-022)."""

import numpy as np
import pytest

from barrier_scene import scene_reads
from stb_plus.build.barrier_parts import (
    CRASH,
    CRASH_AD,
    CRASH_DEPTH_M,
    KINDS,
    LAYER_DEPTH_M,
    MAX_LAYERS,
    SECTIONS,
    STANDOFF,
    STEEL,
    parts_for,
)
from stb_plus.build.barrier_reads import fit_barriers
from stb_plus.build.barriers import keepout_points
from test_build_barriers import _plan, wall
from test_build_edge_frames import straight_document


def test_each_layer_is_a_crash_block_then_standoffs_and_the_rails_move_back():
    parts = {p.part: p for p in parts_for("armco", 2)}
    assert list(parts) == ["crash_0", "standoff_0", "crash_1", "standoff_1", "rail", "posts"]
    # Layer k stands LAYER_DEPTH_M deeper than k - 1: crash, then standoffs behind it.
    assert SECTIONS["crash_1"][:, 0].min() == pytest.approx(LAYER_DEPTH_M)
    assert SECTIONS["crash_1"][:, 0].max() == pytest.approx(LAYER_DEPTH_M + CRASH_DEPTH_M)
    assert parts["standoff_1"].size[1:] == pytest.approx(
        (LAYER_DEPTH_M + CRASH_DEPTH_M, 2 * LAYER_DEPTH_M)
    )
    # The rails and posts start behind the last layer.
    assert parts["rail"].section == "armco_2"
    assert SECTIONS["armco_2"][:, 0].min() == pytest.approx(2 * LAYER_DEPTH_M)
    assert parts["posts"].size[1] > 2 * LAYER_DEPTH_M
    assert {parts[p].material for p in ("crash_0", "crash_1")} == {CRASH}
    assert {parts[p].material for p in ("standoff_0", "standoff_1")} == {STANDOFF}


def test_the_ad_surface_goes_on_the_outermost_crash_block_only():
    parts = {p.part: p for p in parts_for("armco", 3, ad=True)}
    assert parts["crash_0"].material == CRASH_AD
    assert parts["crash_1"].material == parts["crash_2"].material == CRASH
    # Without layers there is nothing to put an ad on.
    assert parts_for("armco", 0, ad=True) == KINDS["armco"]


def test_layers_belong_to_a_metal_barrier_within_the_limit():
    assert parts_for("concrete") == KINDS["concrete"]
    for kind, layers in (("tyreWall", 1), ("armco", MAX_LAYERS + 1), ("armco", -1)):
        with pytest.raises(ValueError, match="diffusion layers"):
            parts_for(kind, layers)


def test_a_layered_barrier_is_planned_shipped_and_kept_clear_of_by_its_full_depth():
    document = straight_document(count=12)
    plan = _plan([wall(kind="armco", layers=3, adSurface=True, sRange=[1.0, 21.0])], document)
    assert (plan.frames[0].layers, plan.frames[0].ad) == (3, True)
    meshes, report = fit_barriers(plan, scene_reads(plan))
    assert report.unread == 0
    assert {m.material for m in meshes} == {CRASH_AD, CRASH, STANDOFF, STEEL}
    # The scatter keeps clear of the rails behind all three layers.
    reach = {round(-9.0 - d, 6) for d in (0.0, 3 * LAYER_DEPTH_M + 0.21)}
    assert reach <= set(np.round(keepout_points(plan)[:, 1], 6))
    with pytest.raises(ValueError, match="diffusion layers"):
        _plan([wall(kind="concrete", layers=1)])
