"""The rubber on the real wear masks (T-119, T-125): it goes where the load goes."""

import json
from pathlib import Path

import pytest

from stb_plus.build import prepare, road_atlas
from stb_plus.build.road_look import WearExtras, default_look, worn_look
from stb_plus.build.wear_check import HARD_CORNER_G, row_rubber, rubber_report
from stb_plus.build.wear_maps import road_layers
from stb_plus.build.wear_track import wear_track
from stb_plus.core import load_package, open_source
from wear_builders import circle_grid, circle_line

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures"


def test_a_hard_circle_lays_its_rubber_outside_the_line():
    grid = circle_grid()
    atlas = road_atlas(grid, 2.0)
    line = circle_line(speed=32.0)  # 32^2 / 60 / 9.81 = 1.7 g
    layers = road_layers(grid, atlas, line)
    track = wear_track(grid, line)
    assert track.cornering_g.min() > HARD_CORNER_G
    report = rubber_report(grid, atlas, layers, track)
    assert report["hardCornerRows"] > 100
    assert report["outsideShare"] == 1.0
    assert report["cornerPeak"] > 0.5
    assert report["cruisePeak"] is None
    assert report["brakingPeak"] is None
    # Every track row is read (the lap's closing row repeats the first), across the road only.
    rows = row_rubber(grid, atlas, layers, track)
    assert {index for index, _, _ in rows} == set(range(len(track.s) - 1))
    assert all(x.max() <= track.width[index] for index, x, _ in rows)


def test_masks_carry_the_report_of_their_own_rubber():
    grid = circle_grid()
    layers = road_layers(grid, road_atlas(grid, 2.0), circle_line(speed=12.0))
    assert layers.source == "aiLine"
    assert layers.report["hardCornerRows"] == 0
    assert layers.report["outsideShare"] is None
    assert layers.report["cruisePeak"] > 0.0


@pytest.mark.parametrize("name", ["cholla_ridge", "larkspur_downs"])
def test_the_fixtures_rubber_follows_their_measured_loads(name):
    # T-125's check on the real wear maps: the measured racingLine drives the rubber,
    # hard corners lay it on the outside, and braking and cornering out-rubber cruising.
    folder = FIXTURES / name
    document = json.loads((folder / f"{name}.stb-intermediate.json").read_text("utf-8"))
    source = open_source(folder / f"{name}_ac.zip")
    plan = prepare(document, load_package(source))
    look = worn_look(default_look(), plan.grid, source, WearExtras(plan.markings, plan.loads))
    report = look.wear.layers.report
    assert look.wear.layers.source == "racingLine"
    assert report["hardCornerRows"] > 100
    assert report["outsideShare"] >= 0.95
    assert report["cornerPeak"] > report["cruisePeak"] + 0.1
    assert report["brakingPeak"] > report["cruisePeak"] + 0.1
