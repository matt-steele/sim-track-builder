"""Placing the track's flat plan on the earth: the WGS84 ellipsoid and a tangent plane.

The sim's world is flat. Its plan (east = x, north = -z in the kn5 frame) is taken
to be a plane touching the earth at the track's place, with true north turned
`northDeg` clockwise of the plan's north (the editor's sky convention). A plan point
reaches the earth through earth-centred (ECEF) coordinates, which is exact for the
plane; scaling degrees by the earth's radii instead drifts by metres a few
kilometres out. Heights are dropped: each plan point maps to the ground under it.
"""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass
from typing import Any

import numpy as np

WGS84_A = 6_378_137.0
"""WGS84 semi-major axis (equatorial radius), metres."""
WGS84_F = 1.0 / 298.257_223_563
"""WGS84 flattening."""
WGS84_E2 = WGS84_F * (2.0 - WGS84_F)
"""Square of the WGS84 first eccentricity."""
LATITUDE_ROUNDS = 4
"""Rounds of the latitude fix-up leaving ECEF; three already land far below a millimetre."""
MAX_LATITUDE_DEG = 90.0
"""Largest latitude magnitude."""
MAX_LONGITUDE_DEG = 180.0
"""Largest longitude magnitude."""


class GeoError(ValueError):
    """The document gives no usable place on the earth."""


@dataclass(frozen=True)
class GeoFrame:
    """The track's place and the plan's turn against true north.

    Attributes:
        latitude_deg: latitude of the plan's origin, degrees north.
        longitude_deg: longitude of the plan's origin, degrees east.
        north_deg: true north's angle clockwise of the plan's north, degrees.

    """

    latitude_deg: float
    longitude_deg: float
    north_deg: float = 0.0

    def to_lonlat(self, east: np.ndarray, north: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Longitudes and latitudes (degrees) under plan points `east`, `north` (metres)."""
        # Step 1: turn plan axes into true east and north.
        true_e, true_n = plan_to_true(east, north, self.north_deg)
        # Step 2: walk along the tangent plane in ECEF, then read the place underneath.
        origin, axis_e, axis_n = self._axes()
        points = (
            origin[:, None] + axis_e[:, None] * true_e.ravel() + axis_n[:, None] * true_n.ravel()
        )
        lon, lat = from_ecef(points)
        return lon.reshape(np.shape(east)), lat.reshape(np.shape(east))

    def to_plan(self, lon: np.ndarray, lat: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
        """Plan east and north (metres) of ground points at `lon`, `lat` (degrees)."""
        # Step 1: offsets from the origin in ECEF, projected on the plane's axes.
        origin, axis_e, axis_n = self._axes()
        offset = to_ecef(np.ravel(lon), np.ravel(lat)) - origin[:, None]
        true_e, true_n = axis_e @ offset, axis_n @ offset
        # Step 2: back from true axes to the plan's.
        east, north = plan_to_true(true_e, true_n, -self.north_deg)
        return east.reshape(np.shape(lon)), north.reshape(np.shape(lon))

    def _axes(self) -> tuple[np.ndarray, np.ndarray, np.ndarray]:
        """The origin in ECEF and the plane's true east and north unit vectors."""
        lat, lon = np.radians(self.latitude_deg), np.radians(self.longitude_deg)
        origin = to_ecef(np.array([self.longitude_deg]), np.array([self.latitude_deg]))[:, 0]
        axis_e = np.array([-np.sin(lon), np.cos(lon), 0.0])
        axis_n = np.array([-np.sin(lat) * np.cos(lon), -np.sin(lat) * np.sin(lon), np.cos(lat)])
        return origin, axis_e, axis_n


def plan_to_true(
    east: np.ndarray, north: np.ndarray, north_deg: float
) -> tuple[np.ndarray, np.ndarray]:
    """True east and north of plan points, with true north `north_deg` clockwise of plan north.

    Passing `-north_deg` undoes the turn.
    """
    # True north lies along (sin, cos) on the plan; true east a quarter turn clockwise.
    s, c = np.sin(np.radians(north_deg)), np.cos(np.radians(north_deg))
    east, north = np.asarray(east, dtype=float), np.asarray(north, dtype=float)
    return east * c - north * s, east * s + north * c


def to_ecef(lon: np.ndarray, lat: np.ndarray) -> np.ndarray:
    """ECEF coordinates (3, n), metres, of places at height 0 on the WGS84 ellipsoid."""
    lon_r, lat_r = np.radians(np.asarray(lon, float)), np.radians(np.asarray(lat, float))
    # Radius of curvature in the prime vertical at each latitude.
    prime = WGS84_A / np.sqrt(1.0 - WGS84_E2 * np.sin(lat_r) ** 2)
    return np.stack(
        [
            prime * np.cos(lat_r) * np.cos(lon_r),
            prime * np.cos(lat_r) * np.sin(lon_r),
            prime * (1.0 - WGS84_E2) * np.sin(lat_r),
        ]
    )


def from_ecef(points: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Longitudes and latitudes (degrees) under ECEF points (3, n); heights are dropped."""
    x, y, z = points
    lon = np.arctan2(y, x)
    across = np.hypot(x, y)
    # Start from the spherical latitude and refine; each round gains several digits.
    lat = np.arctan2(z, across * (1.0 - WGS84_E2))
    for _ in range(LATITUDE_ROUNDS):
        prime = WGS84_A / np.sqrt(1.0 - WGS84_E2 * np.sin(lat) ** 2)
        lat = np.arctan2(z + WGS84_E2 * prime * np.sin(lat), across)
    return np.degrees(lon), np.degrees(lat)


def frame_of(document: Mapping[str, Any]) -> GeoFrame:
    """The track's place from a stb-intermediate document.

    Reads `meta.geo` (set by a DEM import), else the sky's `location`; the turn comes
    from `sky.northDeg` (0 when absent). Raises GeoError when neither place is given
    or a value is out of range.
    """
    # Step 1: prefer the DEM anchor, which is the plan's true origin.
    sky = document.get("sky") or {}
    place = (document.get("meta") or {}).get("geo") or sky.get("location")
    if not place:
        raise GeoError("the document has no place: neither meta.geo nor sky.location is set")
    # Step 2: check the numbers before trusting them.
    lat, lon = float(place["latitudeDeg"]), float(place["longitudeDeg"])
    north = float(sky.get("northDeg", 0.0))
    if not (abs(lat) < MAX_LATITUDE_DEG and abs(lon) <= MAX_LONGITUDE_DEG and np.isfinite(north)):
        raise GeoError(f"place out of range: latitude {lat}, longitude {lon}, north {north}")
    return GeoFrame(lat, lon, north)
