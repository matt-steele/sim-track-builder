//! The repeating colours of a kerb (T-234): a few colours that follow each other along
//! the kerb, each for one band of a chosen length, then repeat. The default is the red
//! and white kerb of every circuit.

use serde::{Deserialize, Serialize};

/// Fewest colours a kerb's pattern may have.
pub const MIN_COLOURS: usize = 2;
/// Most colours a kerb's pattern may have.
pub const MAX_COLOURS: usize = 4;
/// Shortest a colour's band along the kerb may be, metres.
pub const MIN_BAND_M: f64 = 0.2;
/// Longest a colour's band along the kerb may be, metres.
pub const MAX_BAND_M: f64 = 5.0;
/// Most different colour patterns one track's kerbs may use, the default included: they
/// share one texture, a slot each.
pub const MAX_SCHEMES: usize = 8;
/// Kerb red (R, G, B).
pub const KERB_RED: [u8; 3] = [200, 30, 26];
/// Kerb white (R, G, B).
pub const KERB_WHITE: [u8; 3] = [232, 232, 226];
/// Metres one colour's band is, by default.
pub const DEFAULT_BAND_M: f64 = 1.0;

/// A kerb's colours: the pattern and how long each colour's band is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KerbColours {
    /// The colours in order along the kerb, `[red, green, blue]` each, 2 to 4 of them.
    pub colours: Vec<[u8; 3]>,
    /// How far each colour runs along the kerb before the next, metres.
    pub band_m: f64,
}

impl Default for KerbColours {
    /// Red then white, a metre each.
    fn default() -> Self {
        Self {
            colours: vec![KERB_RED, KERB_WHITE],
            band_m: DEFAULT_BAND_M,
        }
    }
}

impl KerbColours {
    /// Checks the number of colours and the band length.
    ///
    /// # Errors
    /// A sentence for the user naming what is out of range.
    pub fn check(&self) -> Result<(), String> {
        if !(MIN_COLOURS..=MAX_COLOURS).contains(&self.colours.len()) {
            return Err(format!(
                "a kerb's pattern needs {MIN_COLOURS} to {MAX_COLOURS} colours"
            ));
        }
        if !(MIN_BAND_M..=MAX_BAND_M).contains(&self.band_m) {
            return Err(format!(
                "a kerb's colour bands must be {MIN_BAND_M} to {MAX_BAND_M} m long"
            ));
        }
        Ok(())
    }

    /// Metres before the whole pattern repeats: every colour's band once.
    #[must_use]
    pub fn period_m(&self) -> f64 {
        self.band_m * self.colours.len() as f64
    }

    /// The colour at `v` along one repeat of the pattern, 0 to 1 (wrapped).
    #[must_use]
    pub fn colour_at(&self, v: f32) -> [u8; 3] {
        let count = self.colours.len();
        let index = (v.rem_euclid(1.0) * count as f32) as usize;
        self.colours[index.min(count - 1)]
    }
}

/// The distinct patterns of `all`, in order of first use, behind the default pattern
/// which is always first (slot 0). A kerb's slot is its pattern's place in this list.
#[must_use]
pub fn schemes_of<'a>(all: impl IntoIterator<Item = Option<&'a KerbColours>>) -> Vec<KerbColours> {
    let mut schemes = vec![KerbColours::default()];
    for colours in all.into_iter().flatten() {
        if !schemes.contains(colours) {
            schemes.push(colours.clone());
        }
    }
    schemes
}

#[cfg(test)]
mod tests;
