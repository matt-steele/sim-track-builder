//! The map projection an elevation file is drawn in, read from its GeoTIFF keys, and the
//! file's vertical units.
//!
//! The importer knows latitude and longitude on the common WGS84-like datums (their
//! differences, a metre or two, are far below what a height map shows), UTM zones on
//! those datums, and Web Mercator. Anything else is refused by name, so a user knows to
//! reproject the file.

use super::error::DemError;
use super::geodesy::{utm_forward, web_mercator};
use crate::sky::GeoPoint;

/// GeoKey: model type (1 projected, 2 geographic).
pub const KEY_MODEL_TYPE: u16 = 1024;
/// GeoKey: raster type (1 pixel is area, 2 pixel is point).
pub const KEY_RASTER_TYPE: u16 = 1025;
/// GeoKey: geographic coordinate system (an EPSG code).
pub const KEY_GEOGRAPHIC_TYPE: u16 = 2048;
/// GeoKey: angular units of a geographic system.
pub const KEY_GEOG_ANGULAR_UNITS: u16 = 2054;
/// EPSG angular units the importer takes: degree and degree (supplier to define).
const DEGREE_UNITS: [u16; 2] = [9102, 9122];
/// GeoKey: projected coordinate system (an EPSG code).
pub const KEY_PROJECTED_TYPE: u16 = 3072;
/// GeoKey: linear units of the projection.
pub const KEY_PROJ_LINEAR_UNITS: u16 = 3076;
/// GeoKey: vertical units of the heights.
pub const KEY_VERTICAL_UNITS: u16 = 4099;
/// Model type value: projected.
const MODEL_PROJECTED: u16 = 1;
/// Model type value: geographic.
const MODEL_GEOGRAPHIC: u16 = 2;
/// Raster type value: each value is the height at its pixel's corner point.
const RASTER_PIXEL_IS_POINT: u16 = 2;
/// EPSG unit: metre.
const UNIT_METRE: u16 = 9001;
/// EPSG unit: international foot, in metres.
const UNIT_FOOT: (u16, f64) = (9002, 0.3048);
/// EPSG unit: US survey foot, in metres.
const UNIT_US_FOOT: (u16, f64) = (9003, 1200.0 / 3937.0);
/// Geographic systems on a WGS84-like datum: WGS84, NAD83, ETRS89, GDA94, GDA2020,
/// NZGD2000, NAD83(CSRS) and NAD83(2011).
const GEOGRAPHIC_CODES: [u16; 8] = [4326, 4269, 4258, 4283, 7844, 4167, 4617, 6318];
/// Web Mercator, and its old unofficial code.
const WEB_MERCATOR_CODES: [u16; 2] = [3857, 3785];
/// UTM families: first code, first zone, last zone, south of the equator. WGS84 north
/// and south, NAD83, ETRS89, GDA94 (MGA) and GDA2020 (MGA).
const UTM_FAMILIES: [(u16, u8, u8, bool); 6] = [
    (32601, 1, 60, false),
    (32701, 1, 60, true),
    (26901, 1, 23, false),
    (25828, 28, 38, false),
    (28348, 48, 58, true),
    (7846, 46, 59, true),
];

/// A map projection the importer can place points in.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Crs {
    /// x is longitude and y latitude, degrees.
    Geographic,
    /// A UTM zone, metres.
    Utm {
        /// The zone, 1 to 60.
        zone: u8,
        /// Whether northings start 10,000 km south of the equator.
        south: bool,
    },
    /// Web Mercator, metres.
    WebMercator,
}

impl Crs {
    /// The file's x and y for `place`.
    #[must_use]
    pub fn project(self, place: GeoPoint) -> (f64, f64) {
        // Each projection's own maths.
        match self {
            Self::Geographic => (place.longitude_deg, place.latitude_deg),
            Self::Utm { zone, south } => utm_forward(place, zone, south),
            Self::WebMercator => web_mercator(place),
        }
    }
}

/// What the GeoTIFF keys say about a file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoKeys {
    /// The projection.
    pub crs: Crs,
    /// Whether each value is the height at its pixel's corner (otherwise its centre).
    pub pixel_is_point: bool,
    /// Metres per height unit (1 unless the file says feet).
    pub vertical_scale: f64,
}

/// The value of short key `id` in a GeoKey directory, when it is stored inline.
#[must_use]
pub fn key_value(directory: &[u16], id: u16) -> Option<u16> {
    // A four-short header, then four shorts per key: id, location (0 inline), count, value.
    directory
        .get(4..)?
        .chunks_exact(4)
        .find(|k| k[0] == id && k[1] == 0)
        .map(|k| k[3])
}

/// The UTM zone of projected code `code`, when it is one the importer knows.
#[must_use]
pub fn utm_of(code: u16) -> Option<Crs> {
    // Find the family whose run of codes holds it.
    UTM_FAMILIES.iter().find_map(|&(first, low, high, south)| {
        let offset = code.checked_sub(first)?;
        let zone = u8::try_from(offset).ok()?.checked_add(low)?;
        (zone <= high).then_some(Crs::Utm { zone, south })
    })
}

/// Metres per unit for EPSG linear unit `unit`, when the importer knows it.
#[must_use]
pub fn unit_metres(unit: u16) -> Option<f64> {
    // Metres and the two feet.
    match unit {
        UNIT_METRE => Some(1.0),
        u if u == UNIT_FOOT.0 => Some(UNIT_FOOT.1),
        u if u == UNIT_US_FOOT.0 => Some(UNIT_US_FOOT.1),
        _ => None,
    }
}

/// Reads the projection, raster type and vertical units from GeoKey directory `directory`.
///
/// # Errors
/// [`DemError::NoGeoreference`] without a model type, or
/// [`DemError::UnsupportedProjection`] naming what the importer does not know.
pub fn read_geokeys(directory: &[u16]) -> Result<GeoKeys, DemError> {
    // Step 1: the projection, by model type and EPSG code.
    let unsupported = |what: String| DemError::UnsupportedProjection(what);
    let crs = match key_value(directory, KEY_MODEL_TYPE) {
        Some(MODEL_GEOGRAPHIC) => {
            let code = key_value(directory, KEY_GEOGRAPHIC_TYPE).unwrap_or_default();
            if !GEOGRAPHIC_CODES.contains(&code) {
                return Err(unsupported(format!("EPSG:{code}")));
            }
            let angle = key_value(directory, KEY_GEOG_ANGULAR_UNITS).unwrap_or(DEGREE_UNITS[0]);
            if !DEGREE_UNITS.contains(&angle) {
                return Err(unsupported(format!("angle unit {angle}")));
            }
            Crs::Geographic
        }
        Some(MODEL_PROJECTED) => {
            let code = key_value(directory, KEY_PROJECTED_TYPE).unwrap_or_default();
            let known = WEB_MERCATOR_CODES
                .contains(&code)
                .then_some(Crs::WebMercator)
                .or_else(|| utm_of(code));
            let units = key_value(directory, KEY_PROJ_LINEAR_UNITS).unwrap_or(UNIT_METRE);
            match known {
                Some(crs) if units == UNIT_METRE => crs,
                _ => return Err(unsupported(format!("EPSG:{code}"))),
            }
        }
        Some(other) => return Err(unsupported(format!("model type {other}"))),
        None => return Err(DemError::NoGeoreference),
    };
    // Step 2: where a value sits in its pixel, and the heights' units.
    let vertical = key_value(directory, KEY_VERTICAL_UNITS).unwrap_or(UNIT_METRE);
    let vertical_scale =
        unit_metres(vertical).ok_or_else(|| unsupported(format!("height unit {vertical}")))?;
    Ok(GeoKeys {
        crs,
        pixel_is_point: key_value(directory, KEY_RASTER_TYPE) == Some(RASTER_PIXEL_IS_POINT),
        vertical_scale,
    })
}

#[cfg(test)]
mod tests;
