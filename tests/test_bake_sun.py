"""The sun's place from the document's sky fields, with its fallbacks (FR-40)."""

from __future__ import annotations

from datetime import date

import pytest

from stb_plus.bake import Sun, document_sun, solar_position

PLACE = {"latitudeDeg": 34.9, "longitudeDeg": -117.85}
SKY = {
    "timeH": 12.0,
    "utcOffsetH": -8.0,
    "northDeg": 0.0,
    "date": {"year": 2026, "month": 9, "day": 21},
    "location": PLACE,
}


def test_the_almanac_puts_the_sun_where_it_is_known_to_be():
    # At the equator at an equinox noon the sun is overhead; at the poles' circle it is low.
    _, overhead = solar_position(date(2026, 3, 20), 12.0, (0.0, 0.0))
    assert overhead == pytest.approx(90.0, abs=2.5)
    # London at the June solstice's solar noon: 90 - 51.5 + 23.44 above the south horizon.
    azimuth, elevation = solar_position(date(2026, 6, 21), 12.0, (51.5, 0.0))
    assert elevation == pytest.approx(61.9, abs=0.5)
    assert azimuth == pytest.approx(180.0, abs=2.0)
    # Morning sun stands in the east, evening sun in the west.
    assert 60 < solar_position(date(2026, 6, 21), 7.0, (51.5, 0.0))[0] < 110
    assert 250 < solar_position(date(2026, 6, 21), 17.0, (51.5, 0.0))[0] < 300


def test_the_documents_sky_fields_place_the_sun_and_north_turns_it():
    # At 117.85 W in zone -8 on 21 Sep, 12:00 is a quarter of an hour past solar noon.
    sun = document_sun({"sky": SKY})
    assert sun.source == "sky"
    # The zone is stated here; without it the report says it was guessed from the longitude.
    assert not sun.zone_guessed
    assert sun.as_dict()["zoneGuessed"] is False
    no_zone = {k: v for k, v in SKY.items() if k != "utcOffsetH"}
    assert document_sun({"sky": no_zone}).as_dict()["zoneGuessed"] is True
    assert not sun.raised
    assert sun.elevation_deg == pytest.approx(90 - 34.9 + 0.6, abs=1.0)
    assert sun.azimuth_deg == pytest.approx(187.0, abs=2.0)
    turned = document_sun({"sky": SKY | {"northDeg": 30.0}})
    assert turned.azimuth_deg == pytest.approx(sun.azimuth_deg + 30.0)
    east, north, up = Sun(90.0, 0.0, "sky").towards()
    assert (east, north, up) == pytest.approx((1.0, 0.0, 0.0), abs=1e-9)
    assert sun.as_dict()["source"] == "sky"
    assert set(sun.as_dict()) == {"azimuthDeg", "elevationDeg", "source", "raised", "zoneGuessed"}


def test_missing_fields_fall_back_and_say_so():
    no_place = {key: value for key, value in SKY.items() if key != "location"}
    from_geo = document_sun({"sky": no_place, "meta": {"geo": PLACE}})
    assert from_geo.source == "sky time, meta.geo place"
    assert from_geo.elevation_deg == pytest.approx(document_sun({"sky": SKY}).elevation_deg)
    # No zone: the whole hour nearest the longitude (-8 here), so the same sun.
    no_zone = {key: value for key, value in SKY.items() if key != "utcOffsetH"}
    assert document_sun({"sky": no_zone}).azimuth_deg == pytest.approx(
        document_sun({"sky": SKY}).azimuth_deg
    )
    for document in ({}, {"sky": no_place}, {"sky": {"location": PLACE}}):
        assert document_sun(document) == Sun(225.0, 45.0, "default")
    # A night-time setting is raised to the lowest sun that still lights the scene.
    night = document_sun({"sky": SKY | {"timeH": 2.0}})
    assert night.raised
    assert night.elevation_deg == 5.0
