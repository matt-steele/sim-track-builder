//! The wind field (STBG-19): air velocity at a point and time. A steady mean wind that
//! strengthens with height (power-law shear) plus smooth, repeatable gusts, so a replay
//! with the same seed feels the same wind. Pure maths, no engine types.

/// Height above ground the mean speed is quoted at, metres (the usual 10 m weather height).
pub const REFERENCE_HEIGHT_M: f64 = 10.0;
/// Lowest height the shear law uses, so wind at the ground is finite.
pub const MIN_HEIGHT_M: f64 = 0.5;
/// Mixing constants for the gust hash (a 64-bit finaliser).
const HASH_MUL_A: u64 = 0xff51_afd7_ed55_8ccd;
/// Second mixing constant.
const HASH_MUL_B: u64 = 0xc4ce_b9fe_1a85_ec53;
/// Width of the -1 to 1 range the hash is mapped into.
const SIGNED_RANGE: f64 = 2.0;

/// The wind's settings; part of the track or the session, not of any one car.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindConfig {
    /// Compass-free heading the wind blows towards, degrees from +X towards +Z.
    pub direction_deg: f64,
    /// Mean speed at [`REFERENCE_HEIGHT_M`], metres per second.
    pub mean_speed_ms: f64,
    /// Shear exponent: speed scales with `(h / reference)^exponent` (0.14 over open ground).
    pub shear_exponent: f64,
    /// Gust strength as a fraction of the local mean speed, 0 for none.
    pub gust_fraction: f64,
    /// Seconds between gust peaks.
    pub gust_period_s: f64,
    /// Metres a gust spreads along the wind, so nearby points gust together.
    pub gust_length_m: f64,
    /// Seed for the gust pattern.
    pub seed: u64,
}

impl Default for WindConfig {
    /// A light breeze over open ground with mild gusts.
    fn default() -> Self {
        Self {
            direction_deg: 0.0,
            mean_speed_ms: 3.0,
            shear_exponent: 0.14,
            gust_fraction: 0.3,
            gust_period_s: 6.0,
            gust_length_m: 60.0,
            seed: 1,
        }
    }
}

/// The wind at any point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindField {
    config: WindConfig,
}

/// Mixes a lattice point and seed into a value in -1 to 1.
fn lattice(seed: u64, cell: i64) -> f64 {
    // A splitmix-style finaliser: cheap, stable on every platform.
    let mut x = seed ^ (cell as u64).wrapping_mul(HASH_MUL_A);
    x ^= x >> 33;
    x = x.wrapping_mul(HASH_MUL_B);
    x ^= x >> 29;
    (x >> 11) as f64 / (1u64 << 53) as f64 * SIGNED_RANGE - 1.0
}

/// Smooth value noise at `x`, in -1 to 1, with a smoothstep between lattice values.
fn smooth_noise(seed: u64, x: f64) -> f64 {
    let cell = x.floor();
    let f = x - cell;
    let eased = f * f * (3.0 - 2.0 * f);
    let a = lattice(seed, cell as i64);
    let b = lattice(seed, cell as i64 + 1);
    a + (b - a) * eased
}

impl WindField {
    /// A field with the given settings.
    #[must_use]
    pub fn new(config: WindConfig) -> Self {
        Self { config }
    }

    /// The settings.
    #[must_use]
    pub fn config(&self) -> &WindConfig {
        &self.config
    }

    /// Unit vector the wind blows towards (X east, Z south; Y is never set by the field).
    #[must_use]
    pub fn heading(&self) -> [f64; 3] {
        let angle = self.config.direction_deg.to_radians();
        [angle.cos(), 0.0, angle.sin()]
    }

    /// Mean speed at `height_agl_m` above the ground, from the shear law.
    #[must_use]
    pub fn mean_speed_at(&self, height_agl_m: f64) -> f64 {
        let height = height_agl_m.max(MIN_HEIGHT_M);
        self.config.mean_speed_ms * (height / REFERENCE_HEIGHT_M).powf(self.config.shear_exponent)
    }

    /// Gust factor around 1 (never below 0) at horizontal `position` (x, z) and `time_s`.
    #[must_use]
    pub fn gust_factor(&self, position: [f64; 2], time_s: f64) -> f64 {
        let c = &self.config;
        if c.gust_fraction <= 0.0 || c.gust_period_s <= 0.0 || c.gust_length_m <= 0.0 {
            return 1.0;
        }
        // Gusts travel with the mean wind: sample the noise at a point that moves downwind.
        let h = self.heading();
        let along = position[0] * h[0] + position[1] * h[2];
        let travelled = along - self.config.mean_speed_ms * time_s;
        let x = time_s / c.gust_period_s + travelled / c.gust_length_m;
        (1.0 + c.gust_fraction * smooth_noise(c.seed, x)).max(0.0)
    }

    /// Wind velocity in metres per second at a world `position` (x, y, z), `height_agl_m`
    /// above the ground there, at `time_s`.
    #[must_use]
    pub fn velocity(&self, position: [f64; 3], height_agl_m: f64, time_s: f64) -> [f64; 3] {
        let speed =
            self.mean_speed_at(height_agl_m) * self.gust_factor([position[0], position[2]], time_s);
        let h = self.heading();
        [h[0] * speed, 0.0, h[2] * speed]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn calm_gustless() -> WindConfig {
        WindConfig {
            gust_fraction: 0.0,
            ..WindConfig::default()
        }
    }

    #[test]
    fn lattice_is_repeatable_and_in_range() {
        assert_eq!(lattice(7, 3), lattice(7, 3));
        assert_ne!(lattice(7, 3), lattice(8, 3));
        for cell in -50..50 {
            assert!((-1.0..=1.0).contains(&lattice(1, cell)));
        }
    }

    #[test]
    fn noise_hits_lattice_values_and_stays_smooth() {
        assert!((smooth_noise(1, 4.0) - lattice(1, 4)).abs() < 1e-12);
        let step = (smooth_noise(1, 4.501) - smooth_noise(1, 4.5)).abs();
        assert!(step < 0.01);
    }

    #[test]
    fn heading_follows_the_direction() {
        let east = WindField::new(WindConfig::default()).heading();
        assert!((east[0] - 1.0).abs() < 1e-12);
        let south = WindField::new(WindConfig {
            direction_deg: 90.0,
            ..WindConfig::default()
        })
        .heading();
        assert!((south[2] - 1.0).abs() < 1e-12);
    }

    #[test]
    fn mean_speed_is_the_reference_at_ten_metres_and_grows_with_height() {
        let field = WindField::new(calm_gustless());
        assert!((field.mean_speed_at(REFERENCE_HEIGHT_M) - 3.0).abs() < 1e-12);
        assert!(field.mean_speed_at(40.0) > field.mean_speed_at(10.0));
        assert!(field.mean_speed_at(0.0) > 0.0);
        assert_eq!(field.config().seed, 1);
    }

    #[test]
    fn no_gusts_means_a_steady_factor_of_one() {
        let field = WindField::new(calm_gustless());
        assert_eq!(field.gust_factor([5.0, 9.0], 12.3), 1.0);
        let flat = WindField::new(WindConfig {
            gust_period_s: 0.0,
            ..WindConfig::default()
        });
        assert_eq!(flat.gust_factor([0.0, 0.0], 1.0), 1.0);
    }

    #[test]
    fn gusts_vary_but_stay_within_their_fraction() {
        let field = WindField::new(WindConfig::default());
        let samples: Vec<f64> = (0..200)
            .map(|i| field.gust_factor([0.0, 0.0], f64::from(i) * 0.37))
            .collect();
        assert!(samples.iter().all(|g| (0.7..=1.3).contains(g)));
        let spread = samples.iter().copied().fold(0.0_f64, f64::max)
            - samples.iter().copied().fold(9.0_f64, f64::min);
        assert!(spread > 0.1);
    }

    #[test]
    fn velocity_points_downwind_and_is_deterministic() {
        let field = WindField::new(WindConfig::default());
        let a = field.velocity([10.0, 2.0, 5.0], 10.0, 3.0);
        assert_eq!(a, field.velocity([10.0, 2.0, 5.0], 10.0, 3.0));
        assert!(a[0] > 0.0);
        assert_eq!(a[1], 0.0);
        assert!(a[2].abs() < 1e-12);
    }
}
