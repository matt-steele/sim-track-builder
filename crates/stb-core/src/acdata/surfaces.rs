//! `data/surfaces.ini`: grip and behaviour for each surface key.

use super::ini::IniWriter;
use crate::scene::Surface;

/// One `[SURFACE_n]` section. Field names follow the file's keys.
#[derive(Debug, Clone, PartialEq)]
pub struct SurfaceDef {
    /// Key the collision mesh names carry (`ROAD` in `01ROAD1`).
    pub key: &'static str,
    /// Tyre grip multiplier.
    pub friction: f64,
    /// Rolling damping.
    pub damping: f64,
    /// Sound played, or empty.
    pub wav: &'static str,
    /// Pitch of the sound.
    pub wav_pitch: f64,
    /// Force-feedback effect: `NULL` or an effect number as text.
    pub ff_effect: &'static str,
    /// How much dirt the surface throws onto tyres, 0 to 1.
    pub dirt_additive: f64,
    /// Seconds off this surface before a black flag, 0 for never.
    pub black_flag_time: f64,
    /// Whether laps on it count.
    pub is_valid_track: bool,
    /// Height of surface bumps, metres.
    pub sin_height: f64,
    /// Length of surface bumps, metres.
    pub sin_length: f64,
    /// Whether it is pit lane.
    pub is_pitlane: bool,
    /// Strength of vibration through the wheel.
    pub vibration_gain: f64,
    /// Wavelength of the vibration, metres.
    pub vibration_length: f64,
}

/// Mugello's `TARMAC-MUG-A` grip multiplier, used for the road and as the neutral base.
const ROAD_FRICTION: f64 = 0.99;
/// Mugello's `GRS-CUT` grip multiplier.
const GRASS_FRICTION: f64 = 0.6;
/// Sound the grass plays.
const GRASS_WAV: &str = "grass.wav";
/// Dirt the grass throws onto tyres, 0 to 1.
const GRASS_DIRT_ADDITIVE: f64 = 1.0;
/// Seconds on grass before a black flag.
const GRASS_BLACK_FLAG_S: f64 = 10.0;
/// Height of grass bumps, metres.
const GRASS_SIN_HEIGHT_M: f64 = 0.03;
/// Length of grass bumps, metres.
const GRASS_SIN_LENGTH_M: f64 = 0.5;
/// Strength of the vibration on grass.
const GRASS_VIBRATION_GAIN: f64 = 0.2;
/// Wavelength of the vibration on grass, metres.
const GRASS_VIBRATION_LENGTH_M: f64 = 0.6;
/// Asphalt runoff's grip multiplier (design starting value, to tune in AC).
const RUNOFF_FRICTION: f64 = 0.97;
/// A gravel trap's grip multiplier.
const GRAVEL_FRICTION: f64 = 0.55;
/// A gravel trap's rolling damping, which slows the car.
const GRAVEL_DAMPING: f64 = 0.12;
/// Height of gravel bumps, metres.
const GRAVEL_SIN_HEIGHT_M: f64 = 0.02;
/// Length of gravel bumps, metres.
const GRAVEL_SIN_LENGTH_M: f64 = 0.3;
/// Sand's grip multiplier.
const SAND_FRICTION: f64 = 0.5;
/// Sand's rolling damping.
const SAND_DAMPING: f64 = 0.15;
/// Height of sand bumps, metres.
const SAND_SIN_HEIGHT_M: f64 = 0.02;
/// Length of sand bumps, metres.
const SAND_SIN_LENGTH_M: f64 = 0.4;
/// Dirt gravel and sand throw onto tyres, 0 to 1 (as grass).
const LOOSE_DIRT_ADDITIVE: f64 = 1.0;
/// A kerb's grip multiplier (Mugello's `KERB`).
const KERB_FRICTION: f64 = 0.92;
/// Strength of the vibration over a kerb (starting value, to tune in AC).
const KERB_VIBRATION_GAIN: f64 = 0.5;
/// Wavelength of the vibration over a kerb, metres: one red and one white block.
const KERB_VIBRATION_LENGTH_M: f64 = 2.0;
/// The force-feedback effect value that means "none".
const NO_FF_EFFECT: &str = "NULL";

/// Default grip and behaviour for a [`Surface`], modelled on Mugello's
/// `TARMAC-MUG-A` (road) and `GRS-CUT` (grass) sections; the pit lane is road
/// flagged as pit lane. Runoff, gravel and sand use the ground model design's
/// starting values, to tune in an AC test session.
#[must_use]
pub fn surface_def(surface: Surface) -> SurfaceDef {
    // Start from a neutral valid surface and set what differs.
    let base = SurfaceDef {
        key: surface.key(),
        friction: ROAD_FRICTION,
        damping: 0.0,
        wav: "",
        wav_pitch: 0.0,
        ff_effect: NO_FF_EFFECT,
        dirt_additive: 0.0,
        black_flag_time: 0.0,
        is_valid_track: true,
        sin_height: 0.0,
        sin_length: 0.0,
        is_pitlane: false,
        vibration_gain: 0.0,
        vibration_length: 0.0,
    };
    match surface {
        // Tarmac land is paved ground: the road's grip, and every lap on it counts.
        Surface::Road | Surface::Tarmac => base,
        Surface::Runoff | Surface::Gravel | Surface::Sand => off_track_def(surface, &base),
        Surface::Pit => SurfaceDef {
            is_pitlane: true,
            ..base
        },
        // Kerbs count for laps but grip a little less and shake the wheel.
        Surface::Kerb => SurfaceDef {
            friction: KERB_FRICTION,
            vibration_gain: KERB_VIBRATION_GAIN,
            vibration_length: KERB_VIBRATION_LENGTH_M,
            ..base
        },
        Surface::Grass => SurfaceDef {
            friction: GRASS_FRICTION,
            wav: GRASS_WAV,
            dirt_additive: GRASS_DIRT_ADDITIVE,
            black_flag_time: GRASS_BLACK_FLAG_S,
            is_valid_track: false,
            sin_height: GRASS_SIN_HEIGHT_M,
            sin_length: GRASS_SIN_LENGTH_M,
            vibration_gain: GRASS_VIBRATION_GAIN,
            vibration_length: GRASS_VIBRATION_LENGTH_M,
            ..base
        },
    }
}

/// Runoff, gravel or sand: `base` with their grip, drag and bumps. None of them count
/// for laps, and none black-flag a car (they are there to be used).
fn off_track_def(surface: Surface, base: &SurfaceDef) -> SurfaceDef {
    let invalid = SurfaceDef {
        is_valid_track: false,
        ..base.clone()
    };
    match surface {
        Surface::Gravel => SurfaceDef {
            friction: GRAVEL_FRICTION,
            damping: GRAVEL_DAMPING,
            dirt_additive: LOOSE_DIRT_ADDITIVE,
            sin_height: GRAVEL_SIN_HEIGHT_M,
            sin_length: GRAVEL_SIN_LENGTH_M,
            ..invalid
        },
        Surface::Sand => SurfaceDef {
            friction: SAND_FRICTION,
            damping: SAND_DAMPING,
            dirt_additive: LOOSE_DIRT_ADDITIVE,
            sin_height: SAND_SIN_HEIGHT_M,
            sin_length: SAND_SIN_LENGTH_M,
            ..invalid
        },
        _ => SurfaceDef {
            friction: RUNOFF_FRICTION,
            ..invalid
        },
    }
}

/// `surfaces.ini` text for the given surfaces, in order.
#[must_use]
pub fn surfaces_ini(surfaces: &[Surface]) -> String {
    // One [SURFACE_n] section per surface with every field written.
    let flag = |on: bool| u8::from(on);
    let mut ini = IniWriter::default();
    for (index, surface) in surfaces.iter().enumerate() {
        let d = surface_def(*surface);
        ini.section(&format!("SURFACE_{index}"))
            .entry("KEY", d.key)
            .entry("FRICTION", d.friction)
            .entry("DAMPING", d.damping)
            .entry("WAV", d.wav)
            .entry("WAV_PITCH", d.wav_pitch)
            .entry("FF_EFFECT", d.ff_effect)
            .entry("DIRT_ADDITIVE", d.dirt_additive)
            .entry("BLACK_FLAG_TIME", d.black_flag_time)
            .entry("IS_VALID_TRACK", flag(d.is_valid_track))
            .entry("SIN_HEIGHT", d.sin_height)
            .entry("SIN_LENGTH", d.sin_length)
            .entry("IS_PITLANE", flag(d.is_pitlane))
            .entry("VIBRATION_GAIN", d.vibration_gain)
            .entry("VIBRATION_LENGTH", d.vibration_length);
    }
    ini.finish()
}

#[cfg(test)]
mod tests;
