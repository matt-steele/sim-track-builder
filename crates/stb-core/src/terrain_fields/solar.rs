//! Daily solar load: how much sun a node gets over a day compared with level ground.
//! It follows the sun across the sky for the latitude and day, and ignores shadows cast by
//! other terrain, so ridges do not shade valleys (a proxy, good for placing plants).

use super::Field;
use super::slope::gradient;
use crate::terrain::Heightfield;
use std::f64::consts::TAU;

/// Tilt of the Earth's axis, degrees (the sun's declination at the solstices).
const AXIAL_TILT_DEG: f64 = 23.44;
/// Day of the year the declination formula counts from (the spring offset).
const DECLINATION_DAY_OFFSET: f64 = 284.0;
/// Days in the year.
const DAYS_PER_YEAR: f64 = 365.0;
/// Sun directions sampled between sunrise and sunset by default.
pub const DEFAULT_SUN_SAMPLES: usize = 48;
/// Daily sun on level ground below which the day counts as polar night.
const POLAR_NIGHT_SUN: f64 = 1e-9;

/// When and where the sun is measured.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarSpec {
    /// Latitude, degrees north (negative south).
    pub latitude_deg: f64,
    /// Day of the year, 1 to 365 (172 is the June solstice).
    pub day_of_year: u32,
    /// How many times the day is sampled (at least 1).
    pub samples: usize,
}

impl SolarSpec {
    /// The default: 35 degrees north on the 100th day (mid April, near the yearly average).
    pub const DEFAULT: Self = Self {
        latitude_deg: 35.0,
        day_of_year: 100,
        samples: DEFAULT_SUN_SAMPLES,
    };

    /// The sun's directions across the day as unit vectors (east, north, up), the ones
    /// above the horizon only.
    #[must_use]
    pub fn sun_vectors(&self) -> Vec<[f64; 3]> {
        // Declination from the day, then one hour angle per sample across the whole day.
        let day = f64::from(self.day_of_year);
        let decl = (AXIAL_TILT_DEG.to_radians()
            * (TAU * (DECLINATION_DAY_OFFSET + day) / DAYS_PER_YEAR).sin())
        .clamp(-AXIAL_TILT_DEG.to_radians(), AXIAL_TILT_DEG.to_radians());
        let lat = self.latitude_deg.to_radians();
        let n = self.samples.max(1);
        (0..n)
            .map(|i| {
                // Middle of each slice of the day, hour angle -pi (midnight) to pi.
                let hour = ((i as f64 + 0.5) / n as f64 - 0.5) * TAU;
                [
                    -decl.cos() * hour.sin(),
                    decl.sin() * lat.cos() - decl.cos() * lat.sin() * hour.cos(),
                    lat.sin() * decl.sin() + lat.cos() * decl.cos() * hour.cos(),
                ]
            })
            .filter(|v| v[2] > 0.0)
            .collect()
    }
}

impl Default for SolarSpec {
    /// [`SolarSpec::DEFAULT`].
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The sun a node gets over the day, relative to level ground at the same place (1 on
/// level ground; 0 where the slope faces away all day or the sun never rises).
#[must_use]
pub fn solar_load(ground: &Heightfield, sun: &SolarSpec) -> Field {
    // Sum the cosine of the angle between the surface and each sun direction, then divide
    // by what level ground gets.
    let spec = *ground.spec();
    let sun_vectors = sun.sun_vectors();
    let level: f64 = sun_vectors.iter().map(|v| v[2]).sum();
    let mut values = Vec::with_capacity(spec.cols * spec.rows);
    for row in 0..spec.rows {
        for col in 0..spec.cols {
            values.push(if level < POLAR_NIGHT_SUN {
                0.0
            } else {
                (daily_sun(gradient(ground, col, row), &sun_vectors) / level) as f32
            });
        }
    }
    Field::new(spec, values)
}

/// The sun on a surface with height gradient `(east, south)` summed over `sun_vectors`.
fn daily_sun((dx, dz): (f64, f64), sun_vectors: &[[f64; 3]]) -> f64 {
    // The surface normal in (east, north, up); north is -south.
    let length = (dx * dx + dz * dz + 1.0).sqrt();
    let normal = [-dx / length, dz / length, 1.0 / length];
    sun_vectors
        .iter()
        .map(|v| (normal[0] * v[0] + normal[1] * v[1] + normal[2] * v[2]).max(0.0))
        .sum()
}

#[cfg(test)]
mod tests;
