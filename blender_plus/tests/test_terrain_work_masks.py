"""The working grid's masks: washes from its flow, curvature and slope from its heights."""

from __future__ import annotations

from dataclasses import replace

import numpy as np
import pytest

from stb_plus.scatter import LANDFORMS
from stb_plus.terrain import MASKS, WorkingGrid, on_landform, work_masks
from stb_plus.terrain.landform import Landform
from stb_plus.terrain.paint import MacroFrame
from stb_plus.terrain.work_masks import EDGE_CELLS, WASH_FLOW_FULL, edge_cover, wash_beds

SIDE = 64
FRAME = MacroFrame(0.0, 0.0, 640.0)


def _grid() -> WorkingGrid:
    """A valley running down the rows: a hollow along column 32, crests either side.

    Its west half is bare rock, and scree lies along the valley floor.
    """
    x, z = FRAME.texel_centres(SIDE)
    heights = 30.0 * np.abs(x - 320.0) / 320.0 - 15.0 * np.cos((x - 320.0) / 50.0) + 0.02 * z
    flow = np.where(np.abs(x - 320.0) < 10.0, 1.0, 0.1)
    cliff = np.where(x < 320.0, 1.0, 0.0)
    scree = np.where(np.abs(x - 320.0) < 10.0, 1.0, 0.0)
    return WorkingGrid(FRAME, heights, heights, flow, np.ones((SIDE, SIDE)), cliff, scree)


def test_the_masks_scatter_weights_are_the_masks_the_terrain_makes() -> None:
    assert MASKS == LANDFORMS


def test_cover_is_zero_on_the_edge_and_one_inside() -> None:
    cover = edge_cover(SIDE)
    assert cover[0].max() == 0.0
    assert cover[:, -1].max() == 0.0
    assert cover[EDGE_CELLS:-EDGE_CELLS, EDGE_CELLS:-EDGE_CELLS].min() == 1.0


def test_beds_follow_the_gathered_flow() -> None:
    flow = np.zeros((9, 9))
    flow[:, 4] = WASH_FLOW_FULL
    beds = wash_beds(flow)
    assert beds[4, 4] > 0.5
    # The bed is widened by one cell each side, and no further.
    assert beds[4, 3] > 0.0
    assert beds[4, 2] == 0.0


def test_the_masks_name_the_valley_floor_its_crests_and_its_sides() -> None:
    masks = work_masks(_grid())
    middle = np.full(1, 320.0)
    found = masks.all_at(np.array([325.0]), middle)
    assert set(found) == set(MASKS)
    assert found["wash"][0] > 0.8
    assert found["hollow"][0] > 0.5
    assert found["crest"][0] == 0.0
    crest = masks.all_at(np.array([325.0 + 50.0 * np.pi]), middle)
    assert crest["crest"][0] > 0.5
    assert crest["wash"][0] == 0.0
    assert masks.raster("steep").min() >= 0.0
    assert masks.raster("steep").max() <= 1.0
    # Cliff and scree are the working grid's own.
    assert found["scree"][0] > 0.9
    assert found["cliff"][0] == 0.0
    assert masks.at("cliff", np.array([100.0]), middle)[0] > 0.9
    # Off the grid, and on its edge cells, the grid has no say.
    assert masks.at("wash", np.array([325.0, -500.0]), np.array([2.0, 320.0])).max() == 0.0
    with pytest.raises(KeyError):
        masks.raster("lake")


def test_the_masks_are_rasterised_once_and_sampled_only_when_read(monkeypatch) -> None:
    masks = work_masks(_grid())
    assert masks.covered is masks.covered
    calls: list[str] = []
    real = type(masks).raster
    monkeypatch.setattr(
        type(masks), "raster", lambda self, name: calls.append(name) or real(self, name)
    )
    fresh = work_masks(_grid())
    found = fresh.all_at(np.array([325.0]), np.array([320.0]))
    assert len(found) == len(MASKS)
    assert list(found) == list(MASKS)
    assert "wash" in found
    assert "lake" not in found
    assert calls == []
    for _ in range(3):
        fresh.all_at(np.array([325.0]), np.array([320.0]))["wash"]
    assert sorted(calls) == sorted(MASKS)
    with pytest.raises(KeyError):
        found["lake"]


def test_a_landform_takes_the_grids_washes_and_convexity_where_it_reaches() -> None:
    wide = MacroFrame(-640.0, -640.0, 1920.0)
    blank = np.zeros((96, 96))
    own = Landform(wide, blank, blank, blank + 0.01, blank + 0.25)
    assert on_landform(own, None) is own
    mixed = on_landform(own, work_masks(_grid()))
    x, z = np.array([325.0, 325.0 + 50.0 * np.pi, -400.0]), np.full(3, 320.0)
    wash = mixed.at("washes", x, z)
    assert wash[0] > 0.7
    assert wash[1] < 0.1
    assert wash[2] == pytest.approx(0.25)
    convexity = mixed.at("convexity", x, z)
    assert convexity[0] < 0.0 < convexity[1]
    assert convexity[2] == pytest.approx(0.01)
    assert mixed.rise_x is own.rise_x
    assert replace(mixed, washes=own.washes).frame == wide
