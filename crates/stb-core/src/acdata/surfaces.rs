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

/// Default grip and behaviour for a [`Surface`], modelled on Mugello's
/// `TARMAC-MUG-A` (road) and `GRS-CUT` (grass) sections.
#[must_use]
pub fn surface_def(surface: Surface) -> SurfaceDef {
    // Start from a neutral valid surface and set what differs.
    let base = SurfaceDef {
        key: surface.key(),
        friction: 0.99,
        damping: 0.0,
        wav: "",
        wav_pitch: 0.0,
        ff_effect: "NULL",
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
        Surface::Road => base,
        Surface::Grass => SurfaceDef {
            friction: 0.6,
            wav: "grass.wav",
            dirt_additive: 1.0,
            black_flag_time: 10.0,
            is_valid_track: false,
            sin_height: 0.03,
            sin_length: 0.5,
            vibration_gain: 0.2,
            vibration_length: 0.6,
            ..base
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
