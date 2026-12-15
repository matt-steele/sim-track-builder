//! `data/map.ini`: ties `map.png` pixels to world X and Z.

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
    /// World metres per pixel divisor (1 = one pixel per metre).
    pub scale_factor: f64,
    /// Longest side of the map the game will draw, pixels.
    pub max_size: f64,
    /// Pixels from the image's left edge to world X = 0.
    pub x_offset: f64,
    /// Pixels from the image's top edge to world Z = 0.
    pub z_offset: f64,
    /// Size of the car marker, pixels.
    pub drawing_size: f64,
}

/// `map.ini` text for a placement.
#[must_use]
pub fn map_ini(p: &MapPlacement) -> String {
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
    ini.finish()
}

#[cfg(test)]
mod tests;
