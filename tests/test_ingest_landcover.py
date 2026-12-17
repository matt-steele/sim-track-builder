"""WorldCover classes on the grid (T-25; FR-18), offline."""

import numpy as np

from ingest_tiles import cover_square
from stb_plus.ingest import (
    CLASSES,
    ESA_WORLDCOVER,
    FakeFetcher,
    GeoFrame,
    Grid,
    land_cover_on,
    worldcover_url,
)
from stb_plus.ingest.landcover import NO_DATA, WATER

GRID = Grid((-1000.0, -1000.0), 100.0, 21, 21)


def test_urls_name_the_three_degree_square():
    assert worldcover_url(33, -120).endswith("ESA_WorldCover_10m_2021_v200_N33W120_Map.tif")
    assert "S03E006" in worldcover_url(-3, 6)
    assert ESA_WORLDCOVER.tile_deg == 3
    assert ESA_WORLDCOVER.categorical


def test_classes_come_from_the_nearest_pixel():
    # The square's middle is 118.5 W; a frame there splits the grid west and east.
    fake = FakeFetcher({worldcover_url(33, -120): cover_square(33, -120)})
    cover = land_cover_on(GeoFrame(34.5, -118.5), GRID, fake)
    assert cover.values.dtype == np.uint8
    assert set(np.unique(cover.values)) == {10, 60}
    assert (cover.values[:, 0] == 60).all()
    assert (cover.values[:, -1] == 10).all()
    assert cover.unknown == 0
    assert cover.tiles_missing == ()


def test_missing_squares_are_water_and_nodata_stays_unknown():
    cover = land_cover_on(GeoFrame(34.5, -118.5), GRID, FakeFetcher({}))
    assert (cover.values == WATER).all()
    assert len(cover.tiles_missing) == 1
    holes = {worldcover_url(33, -120): cover_square(33, -120, west_class=NO_DATA)}
    cover = land_cover_on(GeoFrame(34.5, -118.5), GRID, FakeFetcher(holes))
    assert cover.unknown == int((cover.values == NO_DATA).sum()) > 0


def test_every_class_has_a_name():
    assert CLASSES[NO_DATA] == "no data"
    assert len(CLASSES) == 12
