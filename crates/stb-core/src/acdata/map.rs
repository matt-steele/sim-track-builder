//! `data/map.ini`: ties `map.png` pixels to world X and Z.

use super::error::{DataError, check_positive};
use super::ini::IniWriter;

/// How a map image sits over the world, in the units of `map.ini`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapPlacement {
    /// Image width, pixels.
    pub width: f64,
    /// Image height, pixels.
    pub height: f64,
    /// Empty border around the track, pixels.
    pub margin: f64,
    /// Metres per pixel: AC maps a world point to `(world + offset) / scale_factor`.
    pub scale_factor: f64,
    /// Longest side of the map the game will draw, pixels.
    pub max_size: f64,
    /// Metres from world X = 0 to the image's left edge (the origin's pixel column times the scale).
    pub x_offset: f64,
    /// Metres from world Z = 0 to the image's top edge (the origin's pixel row times the scale).
    pub z_offset: f64,
    /// Size of the car marker, pixels.
    pub drawing_size: f64,
}

/// `map.ini` text for a placement.
///
/// # Errors
/// [`DataError::BadNumber`] if a size or scale is not a finite positive number,
/// or an offset is not finite.
pub fn map_ini(p: &MapPlacement) -> Result<String, DataError> {
    check_positive(&[
        ("map width", p.width),
        ("map height", p.height),
        ("map scale factor", p.scale_factor),
        ("map max size", p.max_size),
        ("map drawing size", p.drawing_size),
    ])?;
    if !(p.margin.is_finite() && p.x_offset.is_finite() && p.z_offset.is_finite()) {
        return Err(DataError::BadNumber("map margin and offsets"));
    }
    // A single [PARAMETERS] section, keys in Mugello's order.
    let mut ini = IniWriter::default();
    ini.section("PARAMETERS")
        .entry("WIDTH", p.width)
        .entry("HEIGHT", p.height)
        .entry("MARGIN", p.margin)
        .entry("SCALE_FACTOR", p.scale_factor)
        .entry("MAX_SIZE", p.max_size)
        .entry("X_OFFSET", p.x_offset)
        .entry("Z_OFFSET", p.z_offset)
        .entry("DRAWING_SIZE", p.drawing_size);
    Ok(ini.finish())
}

#[cfg(test)]
mod tests;
