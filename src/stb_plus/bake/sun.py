"""Where the sun stands for a track, from the document's sky fields (FR-40).

The editor writes the time of day, the date, the place and where true north lies
(`sky.timeH`, `date`, `location`, `utcOffsetH`, `northDeg`). The sun's direction
follows from them by the usual almanac series (NOAA's low-accuracy formulas, good to
a fraction of a degree). Where a field is missing the next-best source is taken and
named: the place from `meta.geo`, the time zone from the longitude, and with no time
or no place at all a plain afternoon sun. The build never fails for it.
"""

from __future__ import annotations

import math
from dataclasses import dataclass
from datetime import date
from typing import Any

DEFAULT_AZIMUTH_DEG = 225.0
DEFAULT_ELEVATION_DEG = 45.0
"""The sun when the document gives no time or place: mid-afternoon, from the south-west."""
MIN_ELEVATION_DEG = 5.0
"""The lowest the sun is placed: a night-time setting still lights the scene."""
DEGREES_PER_HOUR = 15.0
MINUTES_PER_DEGREE = 4.0
"""The earth turns 15 degrees an hour, one degree every four minutes."""
SOURCE_SKY, SOURCE_GEO, SOURCE_DEFAULT = "sky", "sky time, meta.geo place", "default"
"""What `Sun.source` says: all from the sky fields, the place from `meta.geo`, or neither."""


@dataclass(frozen=True)
class Sun:
    """The sun's place in the plan's frame and where it was taken from.

    Attributes:
        azimuth_deg: clockwise from the plan's north (the scene's +y), degrees.
        elevation_deg: above the horizon, degrees (at least `MIN_ELEVATION_DEG`).
        source: one of the `SOURCE_` names.
        raised: True when the real sun was lower than `MIN_ELEVATION_DEG`.
        zone_guessed: True when the sky fields gave no `utcOffsetH` and the time zone
            was taken as the nearest whole hour to the place's longitude.

    """

    azimuth_deg: float
    elevation_deg: float
    source: str
    raised: bool = False
    zone_guessed: bool = False

    def as_dict(self) -> dict[str, Any]:
        """The sun for the build report."""
        return {
            "azimuthDeg": round(self.azimuth_deg, 2),
            "elevationDeg": round(self.elevation_deg, 2),
            "source": self.source,
            "raised": self.raised,
            "zoneGuessed": self.zone_guessed,
        }

    def towards(self) -> tuple[float, float, float]:
        """The unit vector from the scene to the sun (x east, y north, z up)."""
        azimuth, elevation = math.radians(self.azimuth_deg), math.radians(self.elevation_deg)
        flat = math.cos(elevation)
        return (flat * math.sin(azimuth), flat * math.cos(azimuth), math.sin(elevation))


def solar_position(day: date, utc_hours: float, place: tuple[float, float]) -> tuple[float, float]:
    """(azimuth clockwise from true north, elevation), degrees, at `place` (lat, lon).

    `utc_hours` is the time of `day` in hours, universal time.
    """
    latitude, longitude = math.radians(place[0]), place[1]
    # Step 1: the sun's declination and the equation of time for this moment of the year.
    year_angle = 2.0 * math.pi / 365.0 * (day.timetuple().tm_yday - 1 + (utc_hours - 12.0) / 24.0)
    sin1, cos1 = math.sin(year_angle), math.cos(year_angle)
    sin2, cos2 = math.sin(2 * year_angle), math.cos(2 * year_angle)
    equation_min = 229.18 * (
        0.000075 + 0.001868 * cos1 - 0.032077 * sin1 - 0.014615 * cos2 - 0.040849 * sin2
    )
    declination = (
        0.006918 - 0.399912 * cos1 + 0.070257 * sin1 - 0.006758 * cos2 + 0.000907 * sin2
    ) + (-0.002697 * math.cos(3 * year_angle) + 0.00148 * math.sin(3 * year_angle))
    # Step 2: the hour angle from true solar time, then the sun's height and bearing.
    solar_min = utc_hours * 60.0 + equation_min + MINUTES_PER_DEGREE * longitude
    hour_angle = math.radians(solar_min / MINUTES_PER_DEGREE - 180.0)
    height = math.sin(latitude) * math.sin(declination) + math.cos(latitude) * math.cos(
        declination
    ) * math.cos(hour_angle)
    bearing = math.atan2(
        math.sin(hour_angle),
        math.cos(hour_angle) * math.sin(latitude) - math.tan(declination) * math.cos(latitude),
    )
    return (math.degrees(bearing) + 180.0) % 360.0, math.degrees(math.asin(height))


def document_sun(document: dict[str, Any]) -> Sun:
    """The sun for `document`, from its sky fields or the next-best source (see the module)."""
    sky = document.get("sky") or {}
    place, source = sky.get("location"), SOURCE_SKY
    if place is None:
        place, source = (document.get("meta") or {}).get("geo"), SOURCE_GEO
    if place is None or "timeH" not in sky or "date" not in sky:
        return Sun(DEFAULT_AZIMUTH_DEG, DEFAULT_ELEVATION_DEG, SOURCE_DEFAULT)
    longitude = place["longitudeDeg"]
    # why: without a stated zone, the nearest whole hour to the place's own solar time.
    offset = sky.get("utcOffsetH", round(longitude / DEGREES_PER_HOUR))
    day = date(sky["date"]["year"], sky["date"]["month"], sky["date"]["day"])
    azimuth, elevation = solar_position(
        day, sky["timeH"] - offset, (place["latitudeDeg"], longitude)
    )
    # True north lies `northDeg` clockwise of the plan's north, and the sun with it.
    azimuth = (azimuth + sky.get("northDeg", 0.0)) % 360.0
    raised = elevation < MIN_ELEVATION_DEG
    guessed = "utcOffsetH" not in sky
    return Sun(azimuth, max(elevation, MIN_ELEVATION_DEG), source, raised, guessed)
