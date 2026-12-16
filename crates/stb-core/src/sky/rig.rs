//! The light a sky gives: the sun's direction, colour and strength, the sky's colours
//! (which also light the scene as ambient light), haze and the tone adjustments, worked
//! out from the sun's place, the cloud cover and the haze.
//!
//! Overcast is its own lighting model, not a dimmer sun: as the cover closes, the sun's
//! direct light and its shadows fade almost to nothing, the sky turns an even grey that
//! lights the scene from every side, haze thickens, and contrast and saturation drop.
//! The 3D preview applies the rig; Formula Libre can apply the same numbers.
//!
//! Colours are display (sRGB) values from 0 to 1, as Godot's colour uniforms take them.

use serde::Serialize;

use super::hdri::HdriLook;
use super::solar::SunPosition;

/// An RGB colour, display values 0 to 1.
pub type Rgb = [f64; 3];

/// The sun's strength in clear air overhead. AC's materials scale the sun by
/// `ksDiffuse` (0.6 on our exports), so it is brighter than Godot's default.
pub const SUN_ENERGY: f64 = 1.6;
/// The sky light's strength in full daylight; materials scale it by `ksAmbient`.
pub const AMBIENT_ENERGY: f64 = 0.9;
/// Share of the daylight ambient left at night, so the scene stays readable.
const NIGHT_AMBIENT: f64 = 0.12;
/// How much brighter the sky light is under full overcast (the whole sky glows).
const OVERCAST_AMBIENT_BOOST: f64 = 0.35;
/// Cloud cover where the overcast model starts and where it is complete.
const OVERCAST_FROM: f64 = 0.55;
const OVERCAST_TO: f64 = 0.95;
/// Share of the direct sun that full overcast takes away, and that scattered cloud
/// takes away per unit of cover.
const OVERCAST_SUN_LOSS: f64 = 0.92;
const CLOUD_SUN_LOSS: f64 = 0.25;
/// Elevations (degrees) between which daylight comes up: from civil twilight to day,
/// and from the sun's disc on the horizon to clear of it.
const TWILIGHT_DEG: [f64; 2] = [-6.0, 6.0];
const SUNRISE_DEG: [f64; 2] = [-1.0, 3.0];
/// Below this elevation (degrees) the sky's horizon turns towards sunset colours.
const SUNSET_GLOW_DEG: f64 = 12.0;
/// Optical depth of clean air per air mass, red, green and blue: how much a low sun
/// reddens. Haze multiplies it by up to `1 + HAZE_DEPTH`.
const AIR_DEPTH: Rgb = [0.03, 0.07, 0.16];
const HAZE_DEPTH: f64 = 1.0;
/// Clear and overcast sky colours at the zenith and the horizon, the ground below the
/// horizon, the sunset horizon and zenith tints, and the night sky.
const CLEAR_ZENITH: Rgb = [0.28, 0.45, 0.72];
const CLEAR_HORIZON: Rgb = [0.70, 0.78, 0.86];
const OVERCAST_ZENITH: Rgb = [0.60, 0.62, 0.65];
const OVERCAST_HORIZON: Rgb = [0.72, 0.73, 0.75];
const GROUND: Rgb = [0.30, 0.32, 0.30];
const SUNSET_HORIZON: Rgb = [0.98, 0.62, 0.38];
const SUNSET_ZENITH: Rgb = [0.24, 0.32, 0.56];
const NIGHT_SKY: Rgb = [0.02, 0.03, 0.06];
/// The pale colour haze lends the horizon, and the most of it.
const HAZE_COLOUR: Rgb = [0.80, 0.82, 0.85];
const HAZE_HORIZON_SHARE: f64 = 0.5;
/// Cloud undersides under full overcast, and how far towards the sun's colour the lit
/// side of a cloud goes.
const OVERCAST_CLOUD: Rgb = [0.52, 0.54, 0.57];
const CLOUD_SHADE_OF_HORIZON: f64 = 0.75;
const CLOUD_SUN_TINT: f64 = 0.6;
const WHITE: Rgb = [1.0, 1.0, 1.0];
/// Visibility in the clearest and haziest air, metres, and how much overcast adds to
/// the haze. Fog density is `ln(1 / 0.02) / visibility` (2% contrast left there).
const MAX_VISIBILITY_M: f64 = 120_000.0;
const MIN_VISIBILITY_M: f64 = 8_000.0;
const OVERCAST_HAZE: f64 = 0.2;
const CONTRAST_THRESHOLD_LN: f64 = 3.912;
/// Tone changes under full overcast: exposure up, contrast and saturation down.
const OVERCAST_EXPOSURE: f64 = 0.2;
const OVERCAST_CONTRAST: f64 = 0.1;
const OVERCAST_SATURATION: f64 = 0.2;
/// Rec. 709 luminance weights.
const LUMA: Rgb = [0.2126, 0.7152, 0.0722];

/// Everything a viewer needs to light a track under one sky.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LightRig {
    /// Unit vector towards the sun in world space (x east, y up, north is -z).
    pub to_sun: [f64; 3],
    /// The sun's colour (brightest channel 1).
    pub sun_colour: Rgb,
    /// The sun's strength; 0 below the horizon.
    pub sun_energy: f64,
    /// How dark the sun's shadows are, 0 (none) to 1.
    pub shadow_opacity: f64,
    /// The sky light's strength (its colour comes from the sky itself).
    pub ambient_energy: f64,
    /// Sky colour straight up, at the horizon, and of the ground below the horizon.
    pub zenith: Rgb,
    /// See [`LightRig::zenith`].
    pub horizon: Rgb,
    /// See [`LightRig::zenith`].
    pub ground: Rgb,
    /// Share of the sky covered by cloud, 0 to 1.
    pub cloud_cover: f64,
    /// Colour of a cloud's sunlit side and of its shaded underside.
    pub cloud_lit: Rgb,
    /// See [`LightRig::cloud_lit`].
    pub cloud_shade: Rgb,
    /// Brightness of the sun's disc in the sky, 0 (hidden) to 1.
    pub sun_disc: f64,
    /// Exponential fog density for distance haze, per metre; its colour is the horizon's.
    pub fog_density: f64,
    /// How overcast the light is, 0 (direct sun) to 1 (fully diffuse); the track
    /// shaders widen and soften highlights by it.
    pub overcast: f64,
    /// Tone mapping exposure, and the contrast and saturation adjustments (1 is none).
    pub exposure: f64,
    /// See [`LightRig::exposure`].
    pub contrast: f64,
    /// See [`LightRig::exposure`].
    pub saturation: f64,
    /// The photographic sky to draw instead of the procedural one, if one is chosen.
    pub hdri: Option<HdriLook>,
}

/// Hermite step from 0 at `edge0` to 1 at `edge1`, as in GLSL.
fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `a` blended towards `b` by `t` (0 is `a`), channel by channel.
fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// `c` scaled by `k`.
fn scale(c: Rgb, k: f64) -> Rgb {
    c.map(|v| v * k)
}

/// How much air the sun's light crosses, relative to overhead (Kasten and Young 1989).
#[must_use]
pub fn air_mass(elevation_deg: f64) -> f64 {
    // Below the horizon, the light that still arrives grazes it.
    let e = elevation_deg.max(0.0);
    1.0 / (e.to_radians().sin() + 0.505_72 * (e + 6.079_95).powf(-1.636_4))
}

/// The unit vector towards a sun at `sun`, with true north `north_deg` clockwise of
/// the plan's north (-z).
#[must_use]
pub fn sun_vector(sun: SunPosition, north_deg: f64) -> [f64; 3] {
    // The bearing on the plan, then east and north parts scaled by the elevation.
    let bearing = (sun.azimuth_deg + north_deg).to_radians();
    let elevation = sun.elevation_deg.to_radians();
    let flat = elevation.cos();
    [bearing.sin() * flat, elevation.sin(), -bearing.cos() * flat]
}

/// The sun's colour (brightest channel 1) and the share of its light that gets through,
/// at `elevation_deg` in air of `haze` (0 to 1).
#[must_use]
pub fn sun_tint(elevation_deg: f64, haze: f64) -> (Rgb, f64) {
    // Light lost on the way, beyond what crossing the air overhead loses.
    let path = air_mass(elevation_deg) - 1.0;
    let through: Rgb = AIR_DEPTH.map(|depth| (-depth * (1.0 + HAZE_DEPTH * haze) * path).exp());
    let brightest = through.iter().copied().fold(f64::MIN_POSITIVE, f64::max);
    let luminance: f64 = through.iter().zip(LUMA).map(|(c, w)| c * w).sum();
    (scale(through, 1.0 / brightest), luminance)
}

/// The sky's zenith, horizon and ground colours for a sun at `elevation_deg`, with
/// `overcast` (0 to 1), `haze` (0 to 1) and `daylight` (0 at night to 1).
fn sky_colours(elevation_deg: f64, overcast: f64, haze: f64, daylight: f64) -> [Rgb; 3] {
    // Clear or grey, then sunset colours near a low sun on a clear day.
    let glow =
        (1.0 - smoothstep(0.0, SUNSET_GLOW_DEG, elevation_deg)) * daylight * (1.0 - overcast);
    let zenith = mix(
        mix(CLEAR_ZENITH, OVERCAST_ZENITH, overcast),
        SUNSET_ZENITH,
        glow,
    );
    let horizon = mix(
        mix(CLEAR_HORIZON, OVERCAST_HORIZON, overcast),
        SUNSET_HORIZON,
        glow,
    );
    let horizon = mix(
        horizon,
        HAZE_COLOUR,
        haze * HAZE_HORIZON_SHARE * (1.0 - glow),
    );
    // Night darkens everything towards the night sky.
    [zenith, horizon, GROUND].map(|c| mix(NIGHT_SKY, c, daylight))
}

/// The light under a sun at `sun`, with true north `north_deg` clockwise of the plan's
/// north, `cloud_cover` and `haze` each 0 to 1.
#[must_use]
pub fn light_rig(sun: SunPosition, north_deg: f64, cloud_cover: f64, haze: f64) -> LightRig {
    // How far into the overcast model the cover is, and how much daylight there is.
    let overcast = smoothstep(OVERCAST_FROM, OVERCAST_TO, cloud_cover);
    let daylight = smoothstep(TWILIGHT_DEG[0], TWILIGHT_DEG[1], sun.elevation_deg);
    let sun_up = smoothstep(SUNRISE_DEG[0], SUNRISE_DEG[1], sun.elevation_deg);
    // The direct sun: reddened by the air, dimmed by cloud, neutral under overcast.
    let (tint, through) = sun_tint(sun.elevation_deg, haze);
    let direct = (1.0 - CLOUD_SUN_LOSS * cloud_cover) * (1.0 - OVERCAST_SUN_LOSS * overcast);
    let sun_colour = mix(tint, WHITE, overcast);
    let [zenith, horizon, ground] = sky_colours(sun.elevation_deg, overcast, haze, daylight);
    // Clouds: a grey underside, lit towards the sun's colour while the sun is up.
    let cloud_shade = scale(
        mix(
            scale(horizon, CLOUD_SHADE_OF_HORIZON),
            OVERCAST_CLOUD,
            overcast,
        ),
        daylight,
    );
    let cloud_lit = mix(
        cloud_shade,
        mix(WHITE, sun_colour, CLOUD_SUN_TINT),
        sun_up * (1.0 - overcast),
    );
    let haze_amount = (haze + OVERCAST_HAZE * overcast).clamp(0.0, 1.0);
    let visibility = MAX_VISIBILITY_M * (MIN_VISIBILITY_M / MAX_VISIBILITY_M).powf(haze_amount);
    LightRig {
        to_sun: sun_vector(sun, north_deg),
        sun_colour,
        sun_energy: SUN_ENERGY * direct * sun_up * through,
        shadow_opacity: direct * sun_up,
        ambient_energy: AMBIENT_ENERGY
            * (NIGHT_AMBIENT + (1.0 - NIGHT_AMBIENT) * daylight)
            * (1.0 + OVERCAST_AMBIENT_BOOST * overcast),
        zenith,
        horizon,
        ground,
        cloud_cover,
        cloud_lit,
        cloud_shade,
        sun_disc: sun_up * (1.0 - overcast),
        fog_density: CONTRAST_THRESHOLD_LN / visibility,
        overcast,
        exposure: 1.0 + OVERCAST_EXPOSURE * overcast,
        contrast: 1.0 - OVERCAST_CONTRAST * overcast,
        saturation: 1.0 - OVERCAST_SATURATION * overcast,
        hdri: None,
    }
}

#[cfg(test)]
mod tests;
