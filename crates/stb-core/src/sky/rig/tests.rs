//! Unit tests for the parent module.
use super::*;

/// A sun at `elevation` degrees, due south.
fn sun_at(elevation: f64) -> SunPosition {
    SunPosition {
        elevation_deg: elevation,
        azimuth_deg: 180.0,
    }
}

/// Luminance of a colour.
fn luma(c: Rgb) -> f64 {
    c.iter().zip(LUMA).map(|(v, w)| v * w).sum()
}

#[test]
fn smoothstep_clamps_and_eases() {
    assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
    assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
    assert_eq!(smoothstep(0.0, 1.0, 0.5), 0.5);
}

#[test]
fn mix_and_scale_work_per_channel() {
    assert_eq!(mix([0.0, 1.0, 0.5], [1.0, 0.0, 0.5], 0.5), [0.5, 0.5, 0.5]);
    assert_eq!(scale([0.5, 1.0, 0.0], 2.0), [1.0, 2.0, 0.0]);
}

#[test]
fn air_mass_is_one_overhead_and_about_38_at_the_horizon() {
    assert!((air_mass(90.0) - 1.0).abs() < 1e-3);
    assert!((air_mass(0.0) - 38.1).abs() < 0.5);
    assert_eq!(air_mass(-5.0), air_mass(0.0));
}

#[test]
fn sun_vector_points_along_the_bearing() {
    // Due south on a north-up plan is +z; due east is +x.
    let south = sun_vector(
        SunPosition {
            elevation_deg: 0.0,
            azimuth_deg: 180.0,
        },
        0.0,
    );
    assert!((south[2] - 1.0).abs() < 1e-9 && south[0].abs() < 1e-9);
    let east = sun_vector(
        SunPosition {
            elevation_deg: 0.0,
            azimuth_deg: 90.0,
        },
        0.0,
    );
    assert!((east[0] - 1.0).abs() < 1e-9);
    // True north turned 90 degrees clockwise of the plan's: north is plan east.
    let north = sun_vector(
        SunPosition {
            elevation_deg: 0.0,
            azimuth_deg: 0.0,
        },
        90.0,
    );
    assert!((north[0] - 1.0).abs() < 1e-9);
    let overhead = sun_vector(sun_at(90.0), 0.0);
    assert!((overhead[1] - 1.0).abs() < 1e-9);
}

#[test]
fn sun_tint_reddens_and_dims_near_the_horizon() {
    let (high, high_through) = sun_tint(60.0, 0.0);
    let (low, low_through) = sun_tint(3.0, 0.0);
    assert_eq!(high.iter().copied().fold(0.0, f64::max), 1.0);
    assert!(low[2] < high[2] && low[2] < low[0], "{low:?}");
    assert!(low_through < high_through);
    // Haze dims a low sun further.
    assert!(sun_tint(3.0, 1.0).1 < low_through);
}

#[test]
fn sky_colours_go_grey_under_overcast_and_dark_at_night() {
    let [clear_zenith, ..] = sky_colours(45.0, 0.0, 0.0, 1.0);
    let [grey_zenith, ..] = sky_colours(45.0, 1.0, 0.0, 1.0);
    let spread = |c: Rgb| c[2] - c[0];
    assert!(spread(grey_zenith) < spread(clear_zenith));
    let [night, ..] = sky_colours(-20.0, 0.0, 0.0, 0.0);
    assert_eq!(night, NIGHT_SKY);
    // A low clear sun warms the horizon.
    let [_, sunset, _] = sky_colours(1.0, 0.0, 0.0, 1.0);
    assert!(sunset[0] > sunset[2]);
}

#[test]
fn overcast_takes_away_the_direct_sun_and_evens_the_light() {
    let clear = light_rig(sun_at(50.0), 0.0, 0.05, 0.1);
    let grey = light_rig(sun_at(50.0), 0.0, 1.0, 0.1);
    assert!(grey.sun_energy < clear.sun_energy * 0.15);
    assert!(grey.shadow_opacity < 0.1 && clear.shadow_opacity > 0.9);
    assert!(grey.ambient_energy > clear.ambient_energy);
    assert!(grey.fog_density > clear.fog_density);
    assert!(grey.contrast < 1.0 && grey.saturation < 1.0 && grey.exposure > 1.0);
    assert_eq!(grey.sun_disc, 0.0);
    assert!((grey.overcast - 1.0).abs() < 1e-9 && clear.overcast == 0.0);
}

#[test]
fn night_has_no_sun_but_keeps_some_ambient() {
    let night = light_rig(sun_at(-30.0), 0.0, 0.1, 0.1);
    assert_eq!(night.sun_energy, 0.0);
    assert_eq!(night.sun_disc, 0.0);
    assert!(night.ambient_energy > 0.0 && night.ambient_energy < AMBIENT_ENERGY * 0.2);
    assert!(luma(night.cloud_shade) < 0.01);
}
