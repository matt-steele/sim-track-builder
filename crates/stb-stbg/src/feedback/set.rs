//! The set of channels in play, routing contacts, time and reads by channel id (STBG-19).

use std::collections::BTreeMap;

use super::channel::{ChannelValue, Contact, FeedbackChannel, Query, Texels};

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

    /// One channel's texture, or `None` for an unknown id or a channel without one.
    #[must_use]
    pub fn texels(&self, id: &str) -> Option<Texels> {
        self.channels.get(id).and_then(|c| c.texels())
    }

    /// Reads one channel, or `None` for an unknown id.
    #[must_use]
    pub fn sample(&self, id: &str, query: &Query) -> Option<ChannelValue> {
        self.channels.get(id).map(|c| c.sample(query))
    }
}
