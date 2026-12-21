//! One feedback session (STBG-26): the rubber, wear and wind channels built from plain numbers,
//! so the Godot bridge only converts types. The runtime creates a session when a track loads,
//! feeds it contacts and time, and reads textures and wind back out each frame.

use super::channel::{
    ChannelSet, ChannelValue, Contact, LayerChannel, LayerKind, Query, RUBBER_ID, Texels, WEAR_ID,
    WIND_ID, WindChannel,
};
use super::layer::TrackLayer;
use super::material::{MaterialParams, REFERENCE_WEAR_PER_M, class_traits};
use super::wind::{WindConfig, WindField};
use crate::manifest::{MaterialClass, RoadSurface};

/// Rubber fades by this share per second (0: marks stay for the session).
pub const RUBBER_DECAY_PER_S: f32 = 0.0;
/// Wear fades by this share per second (0: it never recovers).
pub const WEAR_DECAY_PER_S: f32 = 0.0;
/// A slide this long (metres) raises the class's full dust; shorter slides raise a share of it.
pub const DUST_FULL_SLIP_M: f32 = 2.0;
/// Grip of a contact whose surface the runtime named only by class.
const NEUTRAL_GRIP: f32 = 1.0;

/// The channels in play for one loaded track.
pub struct FeedbackSession {
    channels: ChannelSet,
    time_s: f64,
}

/// Reads a material class from its manifest name (`"asphalt"`, `"kerb_paint"`, ...).
///
/// # Errors
/// Names the unknown class.
pub fn parse_class(name: &str) -> Result<MaterialClass, String> {
    // The manifest's own serde names are the spelling, so parse through them.
    serde_json::from_str::<MaterialClass>(&format!("\"{name}\""))
        .map_err(|_| format!("unknown material class '{name}'"))
}

impl FeedbackSession {
    /// A session over the road grid `spec`, on a lap `length_m` long (`closed` wraps `s`).
    ///
    /// # Errors
    /// Passes on the grid's refusal (no cells, bad spacing or length).
    pub fn new(
        spec: &RoadSurface,
        closed: bool,
        length_m: f64,
        wind: WindConfig,
    ) -> Result<Self, String> {
        let mut channels = ChannelSet::new();
        // One empty layer per layer channel, on the same grid.
        let layer = || TrackLayer::new(spec, closed, length_m);
        let rubber = LayerChannel::new(LayerKind::Rubber, layer()?, RUBBER_DECAY_PER_S);
        let wear = LayerChannel::new(LayerKind::Wear, layer()?, WEAR_DECAY_PER_S);
        channels.register(Box::new(rubber));
        channels.register(Box::new(wear));
        channels.register(Box::new(WindChannel::new(WindField::new(wind))));
        Ok(Self {
            channels,
            time_s: 0.0,
        })
    }

    /// Moves the session clock and every channel on.
    pub fn advance(&mut self, dt_s: f64) {
        self.time_s += dt_s;
        self.channels.advance(dt_s);
    }

    /// A tyre slid `slip_m` at (`s`, `t`) on a surface of class `class`.
    ///
    /// # Errors
    /// Names an unknown class; the contact is then not applied.
    pub fn contact(&mut self, s: f64, t: f64, slip_m: f32, class: &str) -> Result<(), String> {
        let traits = class_traits(parse_class(class)?);
        let material = MaterialParams {
            grip: NEUTRAL_GRIP,
            rolling_resistance: 0.0,
            rubber_affinity: traits.rubber_affinity,
            wear_per_m: traits.wear_rate * REFERENCE_WEAR_PER_M,
            dust: traits.dust,
            is_valid_track: true,
        };
        self.channels.apply(&Contact {
            s,
            t,
            slip_m,
            material,
        });
        Ok(())
    }

    /// How much dust (0 to 1) a tyre sliding `slip_m` on a surface of class `class` raises: the
    /// class's dust (sand and gravel raise plenty, asphalt little) scaled by the slide, in full
    /// from [`DUST_FULL_SLIP_M`]. The runtime's particle effect reads this each frame.
    ///
    /// # Errors
    /// Names an unknown class.
    pub fn dust(&self, class: &str, slip_m: f32) -> Result<f32, String> {
        let traits = class_traits(parse_class(class)?);
        // A negative or not-a-number slide raises nothing; a long one is capped at full dust.
        let share = if slip_m.is_finite() {
            (slip_m / DUST_FULL_SLIP_M).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Ok(traits.dust * share)
    }

    /// The rubber or wear layer as R8 texels, or `None` for another id.
    #[must_use]
    pub fn texels(&self, id: &str) -> Option<Texels> {
        self.channels.texels(id)
    }

    /// Rubber or wear coverage (0 to 1) at (`s`, `t`); 0 for another id.
    #[must_use]
    pub fn coverage(&self, id: &str, s: f64, t: f64) -> f32 {
        match self.channels.sample(id, &self.query(s, t, [0.0; 3], 0.0)) {
            Some(ChannelValue::Scalar(v)) => v,
            _ => 0.0,
        }
    }

    /// Wind velocity (metres per second) at a world `position` and height above ground.
    #[must_use]
    pub fn wind(&self, position: [f64; 3], height_agl_m: f64) -> [f64; 3] {
        let query = self.query(0.0, 0.0, position, height_agl_m);
        match self.channels.sample(WIND_ID, &query) {
            Some(ChannelValue::Vector(v)) => v,
            _ => [0.0; 3],
        }
    }

    /// A query at the session's time.
    fn query(&self, s: f64, t: f64, position: [f64; 3], height_agl_m: f64) -> Query {
        Query {
            s,
            t,
            position,
            height_agl_m,
            time_s: self.time_s,
        }
    }

    /// The channel ids a session always has: rubber, wear, wind.
    #[must_use]
    pub fn ids() -> [&'static str; 3] {
        [RUBBER_ID, WEAR_ID, WIND_ID]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> RoadSurface {
        RoadSurface {
            file: "physics/r.bin".into(),
            columns: 4,
            rows: 3,
            along_spacing_m: 100.0,
            across_min_m: -6.0,
            across_spacing_m: 6.0,
        }
    }

    fn session() -> FeedbackSession {
        FeedbackSession::new(&spec(), true, 400.0, WindConfig::default()).unwrap()
    }

    #[test]
    fn a_bad_grid_is_refused() {
        assert!(FeedbackSession::new(&spec(), true, 0.0, WindConfig::default()).is_err());
    }

    #[test]
    fn classes_parse_by_manifest_name() {
        assert_eq!(parse_class("kerb_paint"), Ok(MaterialClass::KerbPaint));
        assert!(parse_class("lava").unwrap_err().contains("lava"));
    }

    #[test]
    fn sliding_on_asphalt_lays_rubber_and_wear_but_gravel_none() {
        let mut s = session();
        s.contact(100.0, 0.0, 0.5, "gravel").unwrap();
        assert_eq!(s.coverage(RUBBER_ID, 100.0, 0.0), 0.0);
        s.contact(100.0, 0.0, 0.5, "asphalt").unwrap();
        assert!(s.coverage(RUBBER_ID, 100.0, 0.0) > 0.0);
        assert!(s.coverage(WEAR_ID, 100.0, 0.0) > 0.0);
        assert!(s.texels(RUBBER_ID).unwrap().r8.iter().any(|&b| b > 0));
        assert!(s.contact(0.0, 0.0, 1.0, "lava").is_err());
    }

    #[test]
    fn dust_follows_the_class_and_the_length_of_the_slide() {
        let s = session();
        // Sand raises its full dust once the slide is long enough, and half of it at half the length.
        assert_eq!(s.dust("sand", DUST_FULL_SLIP_M * 3.0), Ok(1.0));
        assert_eq!(s.dust("sand", DUST_FULL_SLIP_M / 2.0), Ok(0.5));
        // Asphalt raises little, and no slide raises none; bad lengths raise none.
        let asphalt = s.dust("asphalt", DUST_FULL_SLIP_M).unwrap();
        assert!(asphalt > 0.0 && asphalt < 0.5);
        assert_eq!(s.dust("sand", 0.0), Ok(0.0));
        assert_eq!(s.dust("sand", -1.0), Ok(0.0));
        assert_eq!(s.dust("sand", f32::NAN), Ok(0.0));
        assert!(s.dust("lava", 1.0).unwrap_err().contains("lava"));
    }

    #[test]
    fn coverage_of_an_unknown_id_is_zero_and_wind_has_no_texels() {
        let s = session();
        assert_eq!(s.coverage("nope", 0.0, 0.0), 0.0);
        assert!(s.texels(WIND_ID).is_none());
        assert_eq!(FeedbackSession::ids(), ["rubber", "wear", "wind"]);
    }

    #[test]
    fn wind_blows_downwind_and_the_clock_moves_the_gusts() {
        let mut s = session();
        let before = s.wind([0.0, 0.0, 0.0], 10.0);
        assert!(before[0] > 0.0);
        s.advance(1.5);
        assert_ne!(before, s.wind([0.0, 0.0, 0.0], 10.0));
    }
}
