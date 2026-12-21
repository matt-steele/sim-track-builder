//! The channel interface (STBG-19): what the runtime feeds in (contacts, time) and reads out
//! (a value per channel at a point), with no engine types, so the Godot bridge only converts
//! vectors and byte arrays. A channel is one named feedback: rubber, wear or wind.

use std::collections::BTreeMap;

use super::layer::TrackLayer;
use super::material::MaterialParams;
use super::wind::WindField;

/// Id of the rubber channel.
pub const RUBBER_ID: &str = "rubber";
/// Id of the wear channel.
pub const WEAR_ID: &str = "wear";
/// Id of the wind channel.
pub const WIND_ID: &str = "wind";

/// A tyre sliding on the road: where, how far it slid this step, and what it slid on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contact {
    /// Distance along the racing line, metres.
    pub s: f64,
    /// Offset to the right of the racing line, metres.
    pub t: f64,
    /// Metres the contact patch slid since the last contact.
    pub slip_m: f32,
    /// The surface under it.
    pub material: MaterialParams,
}

/// Where and when a channel is read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Query {
    /// Distance along the racing line, metres.
    pub s: f64,
    /// Offset to the right of the racing line, metres.
    pub t: f64,
    /// World position (x, y, z), metres.
    pub position: [f64; 3],
    /// Height above the ground, metres.
    pub height_agl_m: f64,
    /// Session time, seconds.
    pub time_s: f64,
}

/// What a channel returns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ChannelValue {
    /// One number, such as rubber coverage 0 to 1.
    Scalar(f32),
    /// A world vector, such as wind velocity in metres per second.
    Vector([f64; 3]),
}

/// One kind of feedback. Every method has a no-op default except `id` and `sample`, so a
/// channel implements only what it uses.
pub trait FeedbackChannel {
    /// The channel's stable name.
    fn id(&self) -> &str;
    /// Moves the channel's own clock on (fading marks, for example).
    fn advance(&mut self, _dt_s: f64) {}
    /// Takes a tyre contact.
    fn apply(&mut self, _contact: &Contact) {}
    /// The channel's value for `query`.
    fn sample(&self, query: &Query) -> ChannelValue;
}

/// What a layer channel records from a contact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind {
    /// Rubber laid down by sliding tyres.
    Rubber,
    /// The road surface wearing.
    Wear,
}

/// A track-space layer driven by contacts, fading at `decay_per_s` (0 keeps marks forever).
#[derive(Debug, Clone)]
pub struct LayerChannel {
    kind: LayerKind,
    layer: TrackLayer,
    decay_per_s: f32,
}

impl LayerChannel {
    /// A channel over an empty `layer`.
    #[must_use]
    pub fn new(kind: LayerKind, layer: TrackLayer, decay_per_s: f32) -> Self {
        Self {
            kind,
            layer,
            decay_per_s,
        }
    }

    /// The layer, for exporting its texture.
    #[must_use]
    pub fn layer(&self) -> &TrackLayer {
        &self.layer
    }
}

impl FeedbackChannel for LayerChannel {
    fn id(&self) -> &str {
        match self.kind {
            LayerKind::Rubber => RUBBER_ID,
            LayerKind::Wear => WEAR_ID,
        }
    }

    fn advance(&mut self, dt_s: f64) {
        // Exponential fade: the same result however the time is split into steps.
        if self.decay_per_s > 0.0 {
            self.layer
                .decay((-f64::from(self.decay_per_s) * dt_s).exp() as f32);
        }
    }

    fn apply(&mut self, contact: &Contact) {
        let per_metre = match self.kind {
            LayerKind::Rubber => contact.material.rubber_affinity,
            LayerKind::Wear => contact.material.wear_per_m,
        };
        self.layer
            .deposit(contact.s, contact.t, contact.slip_m * per_metre);
    }

    fn sample(&self, query: &Query) -> ChannelValue {
        ChannelValue::Scalar(self.layer.sample(query.s, query.t))
    }
}

/// The wind as a channel.
#[derive(Debug, Clone, Copy)]
pub struct WindChannel {
    field: WindField,
}

impl WindChannel {
    /// A channel over `field`.
    #[must_use]
    pub fn new(field: WindField) -> Self {
        Self { field }
    }
}

impl FeedbackChannel for WindChannel {
    fn id(&self) -> &str {
        WIND_ID
    }

    fn sample(&self, query: &Query) -> ChannelValue {
        ChannelValue::Vector(
            self.field
                .velocity(query.position, query.height_agl_m, query.time_s),
        )
    }
}

/// The channels in play, by id.
#[derive(Default)]
pub struct ChannelSet {
    channels: BTreeMap<String, Box<dyn FeedbackChannel>>,
}

impl ChannelSet {
    /// An empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a channel. Returns false, leaving the set unchanged, if the id is taken.
    pub fn register(&mut self, channel: Box<dyn FeedbackChannel>) -> bool {
        let id = channel.id().to_string();
        if self.channels.contains_key(&id) {
            return false;
        }
        self.channels.insert(id, channel);
        true
    }

    /// The ids, sorted.
    #[must_use]
    pub fn ids(&self) -> Vec<&str> {
        self.channels.keys().map(String::as_str).collect()
    }

    /// Advances every channel.
    pub fn advance(&mut self, dt_s: f64) {
        for channel in self.channels.values_mut() {
            channel.advance(dt_s);
        }
    }

    /// Gives a contact to every channel.
    pub fn apply(&mut self, contact: &Contact) {
        for channel in self.channels.values_mut() {
            channel.apply(contact);
        }
    }

    /// Reads one channel, or `None` for an unknown id.
    #[must_use]
    pub fn sample(&self, id: &str, query: &Query) -> Option<ChannelValue> {
        self.channels.get(id).map(|c| c.sample(query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feedback::wind::WindConfig;
    use crate::manifest::RoadSurface;

    fn layer() -> TrackLayer {
        let spec = RoadSurface {
            file: "physics/r.bin".into(),
            columns: 4,
            rows: 3,
            along_spacing_m: 100.0,
            across_min_m: -6.0,
            across_spacing_m: 6.0,
        };
        TrackLayer::new(&spec, true, 400.0).unwrap()
    }

    fn material() -> MaterialParams {
        MaterialParams {
            grip: 1.0,
            rolling_resistance: 0.0,
            rubber_affinity: 1.0,
            wear_per_m: 0.5,
            dust: 0.0,
            is_valid_track: true,
        }
    }

    fn contact() -> Contact {
        Contact {
            s: 100.0,
            t: 0.0,
            slip_m: 0.4,
            material: material(),
        }
    }

    fn query() -> Query {
        Query {
            s: 100.0,
            t: 0.0,
            position: [0.0, 0.0, 0.0],
            height_agl_m: 10.0,
            time_s: 0.0,
        }
    }

    #[test]
    fn rubber_and_wear_channels_record_their_own_rate() {
        let mut rubber = LayerChannel::new(LayerKind::Rubber, layer(), 0.0);
        let mut wear = LayerChannel::new(LayerKind::Wear, layer(), 0.0);
        rubber.apply(&contact());
        wear.apply(&contact());
        assert_eq!(rubber.id(), RUBBER_ID);
        assert_eq!(wear.id(), WEAR_ID);
        assert_eq!(rubber.sample(&query()), ChannelValue::Scalar(0.4));
        assert_eq!(wear.sample(&query()), ChannelValue::Scalar(0.2));
        assert_eq!(rubber.layer().cell(1, 1), 0.4);
    }

    #[test]
    fn layers_fade_exponentially_and_never_when_decay_is_zero() {
        let mut fading = LayerChannel::new(LayerKind::Rubber, layer(), 0.1);
        fading.apply(&contact());
        fading.advance(10.0);
        let ChannelValue::Scalar(v) = fading.sample(&query()) else {
            panic!("scalar expected");
        };
        assert!((v - 0.4 * (-1.0_f32).exp()).abs() < 1e-5);
        let mut kept = LayerChannel::new(LayerKind::Rubber, layer(), 0.0);
        kept.apply(&contact());
        kept.advance(1000.0);
        assert_eq!(kept.sample(&query()), ChannelValue::Scalar(0.4));
    }

    #[test]
    fn wind_channel_returns_a_vector_and_ignores_contacts() {
        let mut wind = WindChannel::new(WindField::new(WindConfig::default()));
        wind.apply(&contact());
        wind.advance(1.0);
        assert_eq!(wind.id(), WIND_ID);
        let ChannelValue::Vector(v) = wind.sample(&query()) else {
            panic!("vector expected");
        };
        assert!(v[0] > 0.0);
    }

    #[test]
    fn the_set_routes_contacts_time_and_reads_by_id() {
        let mut set = ChannelSet::new();
        assert!(set.register(Box::new(LayerChannel::new(LayerKind::Rubber, layer(), 0.0))));
        assert!(set.register(Box::new(WindChannel::new(WindField::new(
            WindConfig::default()
        )))));
        assert!(!set.register(Box::new(LayerChannel::new(LayerKind::Rubber, layer(), 0.0))));
        assert_eq!(set.ids(), vec![RUBBER_ID, WIND_ID]);
        set.apply(&contact());
        set.advance(0.5);
        assert_eq!(
            set.sample(RUBBER_ID, &query()),
            Some(ChannelValue::Scalar(0.4))
        );
        assert!(set.sample("nope", &query()).is_none());
    }
}
