//! Kerbs resolved onto the lap: each one's stretch in metres along the centreline,
//! and how wide and how high the kerb is at any distance, which the export's road
//! and kerb meshes read.

use std::fmt;

use super::model::{Kerb, KerbProfile, MAX_ROAD_SHARE, TAPER_M};
use crate::layout::{Layout, station_s};
use crate::pit::Side;

/// Share of a kerb's length each end may taper over at most, so a short kerb still
/// reaches its full width in the middle.
const MAX_TAPER_SHARE: f64 = 1.0 / 3.0;

/// One kerb on the lap.
#[derive(Debug, Clone, PartialEq)]
pub struct KerbSpan {
    /// Which edge.
    pub side: Side,
    /// Where it starts, metres along the lap, 0 up to the lap length.
    pub start_s: f64,
    /// How far it runs, metres (on a circuit it may run past the start line).
    pub length_m: f64,
    /// Full width, metres.
    pub width_m: f64,
    /// Highest rise, metres.
    pub height_m: f64,
    /// Shape across.
    pub profile: KerbProfile,
}

impl KerbSpan {
    /// The kerb's width at `s` metres along a lap of `lap_m` (`closed` when it is a
    /// circuit), before the road limit: 0 outside it, tapering at each end.
    #[must_use]
    pub fn width_at(&self, s: f64, lap_m: f64, closed: bool) -> f64 {
        let into = if closed {
            (s - self.start_s).rem_euclid(lap_m)
        } else {
            s - self.start_s
        };
        if !(0.0..=self.length_m).contains(&into) {
            return 0.0;
        }
        let taper = TAPER_M.min(self.length_m * MAX_TAPER_SHARE);
        let ends = into.min(self.length_m - into);
        self.width_m * (ends / taper).min(1.0)
    }
}

/// A kerb's cross-section at one place: how wide it is and how it rises.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KerbCross {
    /// Width in from the road edge, metres (already held to the road limit).
    pub width_m: f64,
    /// Highest rise, metres.
    pub height_m: f64,
    /// Shape across.
    pub profile: KerbProfile,
}

impl KerbCross {
    /// The rise above the road at `t` across (0 at its inner edge, 1 at the road edge).
    #[must_use]
    pub fn rise_at(&self, t: f64) -> f64 {
        self.height_m * self.profile.rise(t)
    }
}

/// Why a kerb could not be placed on the lap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KerbError {
    /// A station's element is not on the layout; holds the kerb's id.
    NotOnLayout(String),
    /// On an open layout, the kerb ends before it starts; holds its id.
    Backwards(String),
}

impl fmt::Display for KerbError {
    /// A one-line description for logs and the UI.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotOnLayout(id) => write!(f, "kerb {id} is not on the track"),
            Self::Backwards(id) => write!(f, "kerb {id} ends before it starts"),
        }
    }
}

impl std::error::Error for KerbError {}

/// Every kerb of a track on its lap.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct KerbBands {
    /// The kerbs, in the document's order.
    pub spans: Vec<KerbSpan>,
    /// Lap length, metres.
    pub lap_m: f64,
    /// Whether the lap is a circuit, so kerbs may run past its start line.
    pub closed: bool,
}

impl KerbBands {
    /// `kerbs` placed on `layout`, whose element ids are `ids`.
    ///
    /// # Errors
    /// [`KerbError`] for the first kerb that is off the layout or runs backwards.
    pub fn resolve(kerbs: &[Kerb], ids: &[String], layout: &Layout) -> Result<Self, KerbError> {
        let lap_m = layout.length_m;
        let spans = kerbs
            .iter()
            .map(|k| {
                let at = |s| station_s(s, ids, layout).ok_or(KerbError::NotOnLayout(k.id.clone()));
                let (from, to) = (at(&k.start)?, at(&k.end)?);
                let length_m = if layout.closed {
                    (to - from).rem_euclid(lap_m)
                } else if to > from {
                    to - from
                } else {
                    return Err(KerbError::Backwards(k.id.clone()));
                };
                Ok(KerbSpan {
                    side: k.side,
                    start_s: from,
                    length_m,
                    width_m: k.width_m,
                    height_m: k.height_m,
                    profile: k.profile,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            spans,
            lap_m,
            closed: layout.closed,
        })
    }

    /// Whether there are no kerbs.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// The same kerbs measured from `start_s` on a circuit (the export's start line),
    /// so distances match a lap that starts there.
    #[must_use]
    pub fn starting_at(&self, start_s: f64) -> Self {
        let mut moved = self.clone();
        if self.closed && self.lap_m > 0.0 {
            for span in &mut moved.spans {
                span.start_s = (span.start_s - start_s).rem_euclid(self.lap_m);
            }
        }
        moved
    }

    /// The kerb on `side` at `s` metres along the lap, where the road's half width on
    /// that side is `half_width_m`: the widest kerb there, held to [`MAX_ROAD_SHARE`] of
    /// the half width. `None` where there is no kerb.
    #[must_use]
    pub fn cross_at(&self, side: Side, s: f64, half_width_m: f64) -> Option<KerbCross> {
        let limit = half_width_m * MAX_ROAD_SHARE;
        self.spans
            .iter()
            .filter(|k| k.side == side)
            .map(|k| (k, k.width_at(s, self.lap_m, self.closed)))
            .filter(|(_, w)| *w > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, w)| KerbCross {
                width_m: w.min(limit),
                height_m: k.height_m,
                profile: k.profile,
            })
    }

    /// The kerb's width on `side` at `s` (0 where there is none), as [`Self::cross_at`].
    #[must_use]
    pub fn width_at(&self, side: Side, s: f64, half_width_m: f64) -> f64 {
        self.cross_at(side, s, half_width_m)
            .map_or(0.0, |c| c.width_m)
    }
}

#[cfg(test)]
mod tests;
