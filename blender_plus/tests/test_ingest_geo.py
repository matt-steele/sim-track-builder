"""Tangent-plane geodesy (T-23; FR-18): ECEF, the plan frame, north turn, document anchor."""

import numpy as np
import pytest

from stb_plus.ingest import GeoError, GeoFrame, frame_of, plan_to_true
from stb_plus.ingest.geo import WGS84_A, WGS84_E2, from_ecef, to_ecef

CHOLLA = GeoFrame(34.9, -117.85)


def test_ecef_of_the_equator_and_pole():
    points = to_ecef(np.array([0.0, 90.0, 0.0]), np.array([0.0, 0.0, 90.0]))
    assert points[:, 0] == pytest.approx([WGS84_A, 0, 0])
    assert points[:, 1] == pytest.approx([0, WGS84_A, 0], abs=1e-6)
    polar = WGS84_A * np.sqrt(1 - WGS84_E2)
    assert points[:, 2] == pytest.approx([0, 0, polar], abs=1e-6)


def test_from_ecef_undoes_to_ecef_to_a_nanodegree():
    lon = np.array([-117.85, 0.0, 179.5, 12.25])
    lat = np.array([34.9, -60.0, 0.0, 89.0])
    back_lon, back_lat = from_ecef(to_ecef(lon, lat))
    assert back_lon == pytest.approx(lon, abs=1e-9)
    assert back_lat == pytest.approx(lat, abs=1e-9)


def test_a_kilometre_north_on_the_equator_follows_the_meridian_radius():
    lon, lat = GeoFrame(0.0, 0.0).to_lonlat(np.array([0.0]), np.array([1000.0]))
    meridian_radius = WGS84_A * (1 - WGS84_E2)
    assert lon[0] == pytest.approx(0.0, abs=1e-12)
    # A centimetre at this scale is about 9e-8 degrees.
    assert lat[0] == pytest.approx(np.degrees(1000.0 / meridian_radius), abs=9e-8)


def test_plan_round_trip_over_a_few_kilometres_is_exact_to_a_millimetre():
    east, north = np.meshgrid(np.linspace(-3000, 3000, 7), np.linspace(-2500, 2500, 5))
    for frame in (CHOLLA, GeoFrame(-45.0, 170.0, 30.0)):
        lon, lat = frame.to_lonlat(east, north)
        back_e, back_n = frame.to_plan(lon, lat)
        assert lon.shape == east.shape
        assert np.abs(back_e - east).max() < 1e-3
        assert np.abs(back_n - north).max() < 1e-3


def test_origin_maps_to_the_anchor():
    lon, lat = CHOLLA.to_lonlat(np.zeros(1), np.zeros(1))
    assert (lon[0], lat[0]) == pytest.approx((-117.85, 34.9), abs=1e-12)


def test_north_turn_follows_the_editor_convention():
    # True north 90 degrees clockwise of plan north: plan north points true west.
    east, north = plan_to_true(np.array([0.0, 100.0]), np.array([100.0, 0.0]), 90.0)
    assert east == pytest.approx([-100.0, 0.0], abs=1e-9)
    assert north == pytest.approx([0.0, 100.0], abs=1e-9)
    back = plan_to_true(east, north, -90.0)
    assert back[0] == pytest.approx([0.0, 100.0], abs=1e-9)


def test_turned_frame_moves_plan_north_westwards():
    turned = GeoFrame(34.9, -117.85, 90.0)
    lon, lat = turned.to_lonlat(np.array([0.0]), np.array([1000.0]))
    assert lon[0] < -117.85
    assert lat[0] == pytest.approx(34.9, abs=1e-4)


def test_frame_prefers_meta_geo_and_reads_north():
    document = {
        "meta": {"geo": {"latitudeDeg": 10.0, "longitudeDeg": 20.0}},
        "sky": {"location": {"latitudeDeg": 1.0, "longitudeDeg": 2.0}, "northDeg": 15.0},
    }
    assert frame_of(document) == GeoFrame(10.0, 20.0, 15.0)


def test_frame_falls_back_to_the_sky_location():
    document = {"meta": {}, "sky": {"location": {"latitudeDeg": 1.0, "longitudeDeg": 2.0}}}
    assert frame_of(document) == GeoFrame(1.0, 2.0, 0.0)


@pytest.mark.parametrize(
    "document",
    [
        {"meta": {}},
        {"meta": {"geo": {"latitudeDeg": 95.0, "longitudeDeg": 0.0}}},
        {"meta": {"geo": {"latitudeDeg": 0.0, "longitudeDeg": 200.0}}},
        {"meta": {"geo": {"latitudeDeg": float("nan"), "longitudeDeg": 0.0}}},
        {"meta": {"geo": {"latitudeDeg": 0.0, "longitudeDeg": 0.0}}, "sky": {"northDeg": "inf"}},
    ],
)
def test_frame_refuses_a_missing_or_impossible_place(document):
    with pytest.raises(GeoError):
        frame_of(document)
