//! Earth maths for placing a track on a map projection: the WGS84 ellipsoid, the
//! track's flat plan as a plane touching the earth at its place, and the two map
//! projections elevation files use besides latitude and longitude (UTM and Web
//! Mercator).
//!
//! The plan is a local tangent plane: east and north metres from the track's place,
//! measured flat, as the sim's world is flat. A plan point is taken to the earth by
//! going through earth-centred coordinates, which is exact for the plane (a shortcut
//! that scales degrees by the earth's radii drifts by metres a few kilometres out).

// The map projection formulas read best in their published one-letter names.
#![allow(clippy::many_single_char_names)]

use crate::sky::GeoPoint;

/// WGS84 semi-major axis (equatorial radius), metres.
pub const WGS84_A: f64 = 6_378_137.0;
/// WGS84 flattening.
pub const WGS84_F: f64 = 1.0 / 298.257_223_563;
/// UTM scale on the central meridian.
pub const UTM_K0: f64 = 0.9996;
/// UTM false easting, metres.
pub const UTM_FALSE_EASTING_M: f64 = 500_000.0;
/// UTM false northing south of the equator, metres.
pub const UTM_FALSE_NORTHING_SOUTH_M: f64 = 10_000_000.0;
/// Width of one UTM zone, degrees of longitude.
pub const UTM_ZONE_WIDTH_DEG: f64 = 6.0;
/// Longitude of zone 1's western edge, degrees.
const UTM_FIRST_ZONE_WEST_DEG: f64 = -180.0;
/// Rounds of the latitude fix-up when leaving earth-centred coordinates; each round
/// gains several digits, so three are far below a millimetre for points near the surface.
const LATITUDE_ROUNDS: usize = 3;

/// The square of the WGS84 first eccentricity.
fn eccentricity_sq() -> f64 {
    WGS84_F * (2.0 - WGS84_F)
}

/// Earth-centred, earth-fixed coordinates (metres) of `place` at height 0 on the ellipsoid.
#[must_use]
pub fn to_ecef(place: GeoPoint) -> [f64; 3] {
    // The prime-vertical radius at this latitude, then the usual formulas at height 0.
    let (lat, lon) = (
        place.latitude_deg.to_radians(),
        place.longitude_deg.to_radians(),
    );
    let e2 = eccentricity_sq();
    let n = WGS84_A / (1.0 - e2 * lat.sin().powi(2)).sqrt();
    [
        n * lat.cos() * lon.cos(),
        n * lat.cos() * lon.sin(),
        n * (1.0 - e2) * lat.sin(),
    ]
}

/// The latitude and longitude under earth-centred point `p` (its height is dropped).
#[must_use]
pub fn from_ecef(p: [f64; 3]) -> GeoPoint {
    // Longitude is direct; latitude is refined from the spherical first guess.
    let e2 = eccentricity_sq();
    let lon = p[1].atan2(p[0]);
    let r = p[0].hypot(p[1]);
    let mut lat = p[2].atan2(r * (1.0 - e2));
    for _ in 0..LATITUDE_ROUNDS {
        let n = WGS84_A / (1.0 - e2 * lat.sin().powi(2)).sqrt();
        let height = r / lat.cos() - n;
        lat = p[2].atan2(r * (1.0 - e2 * n / (n + height)));
    }
    GeoPoint {
        latitude_deg: lat.to_degrees(),
        longitude_deg: lon.to_degrees(),
    }
}

/// The plane touching the earth at a place, ready to take many points to the earth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TangentPlane {
    /// The place, in earth-centred coordinates.
    origin: [f64; 3],
    /// The plane's true east direction, earth-centred.
    east: [f64; 3],
    /// The plane's true north direction, earth-centred.
    north: [f64; 3],
}

impl TangentPlane {
    /// The plane touching the earth at `origin`.
    #[must_use]
    pub fn new(origin: GeoPoint) -> Self {
        // The local east and north directions in earth-centred coordinates.
        let (lat, lon) = (
            origin.latitude_deg.to_radians(),
            origin.longitude_deg.to_radians(),
        );
        Self {
            origin: to_ecef(origin),
            east: [-lon.sin(), lon.cos(), 0.0],
            north: [-lat.sin() * lon.cos(), -lat.sin() * lon.sin(), lat.cos()],
        }
    }

    /// The point on the earth under the plane's point `east_m`, `north_m` from its origin.
    #[must_use]
    pub fn to_geo(&self, east_m: f64, north_m: f64) -> GeoPoint {
        // Step along the plane's directions from the origin, then read the point back.
        let (o, e, n) = (self.origin, self.east, self.north);
        from_ecef([
            o[0] + east_m * e[0] + north_m * n[0],
            o[1] + east_m * e[1] + north_m * n[1],
            o[2] + east_m * e[2] + north_m * n[2],
        ])
    }
}

/// The UTM zone (1 to 60) holding `longitude_deg`.
#[must_use]
pub fn utm_zone(longitude_deg: f64) -> u8 {
    // Zones are 6 degrees wide from 180 W; 180 E belongs to zone 60.
    let zone = ((longitude_deg - UTM_FIRST_ZONE_WEST_DEG) / UTM_ZONE_WIDTH_DEG).floor() + 1.0;
    zone.clamp(1.0, 60.0) as u8
}

/// The central meridian of UTM zone `zone`, degrees.
#[must_use]
pub fn utm_central_meridian_deg(zone: u8) -> f64 {
    UTM_FIRST_ZONE_WEST_DEG + (f64::from(zone) - 0.5) * UTM_ZONE_WIDTH_DEG
}

/// Easting and northing (metres) of `place` in UTM zone `zone`, north or `south` of the
/// equator, by Krüger's series to the fourth order (well under a millimetre inside a zone
/// and a few zones beyond it).
#[must_use]
pub fn utm_forward(place: GeoPoint, zone: u8, south: bool) -> (f64, f64) {
    // Step 1: the series' constants from the ellipsoid's third flattening.
    let n = WGS84_F / (2.0 - WGS84_F);
    let rect = WGS84_A / (1.0 + n) * (1.0 + n.powi(2) / 4.0 + n.powi(4) / 64.0);
    let alpha = [
        n / 2.0 - 2.0 * n.powi(2) / 3.0 + 5.0 * n.powi(3) / 16.0 + 41.0 * n.powi(4) / 180.0,
        13.0 * n.powi(2) / 48.0 - 3.0 * n.powi(3) / 5.0 + 557.0 * n.powi(4) / 1440.0,
        61.0 * n.powi(3) / 240.0 - 103.0 * n.powi(4) / 140.0,
        49_561.0 * n.powi(4) / 161_280.0,
    ];
    // Step 2: conformal latitude, then the transverse-sphere coordinates.
    let e = eccentricity_sq().sqrt();
    let lat = place.latitude_deg.to_radians();
    let dlon = (place.longitude_deg - utm_central_meridian_deg(zone)).to_radians();
    let t = (lat.sin().atanh() - e * (e * lat.sin()).atanh()).sinh();
    let xi = t.atan2(dlon.cos());
    let eta = (dlon.sin() / t.hypot(1.0)).atanh();
    // Step 3: the series, scaled and offset to UTM's false origin.
    let (mut x, mut y) = (eta, xi);
    for (j, a) in alpha.iter().enumerate() {
        let k = 2.0 * (j as f64 + 1.0);
        x += a * (k * xi).cos() * (k * eta).sinh();
        y += a * (k * xi).sin() * (k * eta).cosh();
    }
    let false_north = if south {
        UTM_FALSE_NORTHING_SOUTH_M
    } else {
        0.0
    };
    (
        UTM_FALSE_EASTING_M + UTM_K0 * rect * x,
        false_north + UTM_K0 * rect * y,
    )
}

/// Web Mercator (EPSG:3857) x and y, metres, of `place`: a sphere of the WGS84 radius.
#[must_use]
pub fn web_mercator(place: GeoPoint) -> (f64, f64) {
    // x is the longitude along the equator; y the Mercator stretch of the latitude.
    let lat = place.latitude_deg.to_radians();
    (
        WGS84_A * place.longitude_deg.to_radians(),
        WGS84_A * (std::f64::consts::FRAC_PI_4 + lat / 2.0).tan().ln(),
    )
}

#[cfg(test)]
mod tests;
