//! Kerbs resolved onto the lap: each one's stretch in metres along the centreline,
//! and how wide and how high the kerb is at any distance, which the kerb meshes read
//! and which pushes the areas, the grass and the land out past the kerb.

use std::fmt;

use super::colours::{KerbColours, schemes_of};
use super::look::KerbShape;
use super::model::{Kerb, TAPER_M};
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
    pub shape: KerbShape,
}

impl KerbSpan {
    /// The kerb's width at `s` metres along a lap of `lap_m` (`closed` when it is a
    /// circuit): 0 outside it, tapering at each end.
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
        let ends = into.min(self.length_m - into);
        self.width_m * (ends / self.taper_m()).min(1.0)
    }

    /// How far each end tapers over, metres: [`TAPER_M`], or a third of a short kerb.
    fn taper_m(&self) -> f64 {
        TAPER_M.min(self.length_m * MAX_TAPER_SHARE)
    }

    /// Where its width bends, metres along the lap from `start_s` on (not wrapped):
    /// its start, the ends of its two tapers, and its end.
    #[must_use]
    pub fn bends(&self) -> [f64; 4] {
        let taper = self.taper_m();
        let end = self.start_s + self.length_m;
        [self.start_s, self.start_s + taper, end - taper, end]
    }
}

/// A kerb's cross-section at one place: how wide it is and how it rises.
#[derive(Debug, Clone, PartialEq)]
pub struct KerbCross {
    /// Width out from the road edge, metres.
    pub width_m: f64,
    /// Highest rise, metres.
    pub height_m: f64,
    /// Shape across.
    pub shape: KerbShape,
}

impl KerbCross {
    /// The rise above the ground at `t` across (0 at the road edge, 1 at its outer edge).
    #[must_use]
    pub fn rise_at(&self, t: f64) -> f64 {
        self.height_m * self.shape.rise(t)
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
            Self::Backwards(id) => write!(
                f,
                "kerb {id} ends before it starts: on an open road a kerb cannot run past the road's start"
            ),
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
                    shape: k.shape(),
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self::placed(spans, lap_m, layout.closed))
    }

    /// `kerbs` placed on `layout`, whose element ids are `ids`, leaving out any kerb
    /// that is off the layout or runs backwards, as the map and the preview do.
    #[must_use]
    pub fn resolve_fitting(kerbs: &[Kerb], ids: &[String], layout: &Layout) -> Self {
        // Each kerb on its own, so one that does not fit drops only itself.
        let spans = kerbs
            .iter()
            .filter_map(|k| Self::resolve(std::slice::from_ref(k), ids, layout).ok())
            .flat_map(|b| b.spans)
            .collect();
        Self::placed(spans, layout.length_m, layout.closed)
    }

    /// Bands of `spans` on a lap, each given its colour pattern's slot in the kerb texture.
    fn placed(mut spans: Vec<KerbSpan>, lap_m: f64, closed: bool) -> Self {
        let schemes = schemes_of(spans.iter().map(|k| k.shape.colours()));
        for span in &mut spans {
            let slot = span
                .shape
                .colours()
                .and_then(|c| schemes.iter().position(|s| s == c))
                .unwrap_or(0);
            span.shape = span.shape.clone().in_slot(slot, schemes.len());
        }
        Self {
            spans,
            lap_m,
            closed,
        }
    }

    /// The colour patterns the kerbs use, in texture slot order (the default first);
    /// the export's and the preview's kerb texture has one slot for each.
    #[must_use]
    pub fn schemes(&self) -> Vec<KerbColours> {
        schemes_of(self.spans.iter().map(|k| k.shape.colours()))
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

    /// The kerb on `side` at `s` metres along the lap: the widest kerb there, with its
    /// profile and its height (which tapers at the ends in step with its width).
    /// `None` where there is no kerb.
    #[must_use]
    pub fn cross_at(&self, side: Side, s: f64) -> Option<KerbCross> {
        self.spans
            .iter()
            .filter(|k| k.side == side)
            .map(|k| (k, k.width_at(s, self.lap_m, self.closed)))
            .filter(|(_, w)| *w > 0.0)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, w)| KerbCross {
                width_m: w,
                // The height tapers with the width, so a tapered end keeps the
                // kerb's slopes rather than standing up as a narrow wall.
                height_m: k.height_m * (w / k.width_m).min(1.0),
                shape: k.shape.clone(),
            })
    }

    /// Every place on `side` where a kerb's width bends ([`KerbSpan::bends`]), metres
    /// along the lap: wrapped into it on a circuit, as they are on an open road. A
    /// mesh that meets the kerbs' outer edge needs a vertex at each, as that edge is
    /// straight only between them.
    #[must_use]
    pub fn bends(&self, side: Side) -> Vec<f64> {
        let wrap = |s: f64| {
            if self.closed && self.lap_m > 0.0 {
                s.rem_euclid(self.lap_m)
            } else {
                s
            }
        };
        self.spans
            .iter()
            .filter(|k| k.side == side)
            .flat_map(KerbSpan::bends)
            .map(wrap)
            .collect()
    }

    /// Where across the kerbs on `side` their profiles bend (0 the road edge, 1 the
    /// outer edge), so a mesh can put a column at each.
    #[must_use]
    pub fn breaks_across(&self, side: Side) -> Vec<f64> {
        self.spans
            .iter()
            .filter(|k| k.side == side)
            .flat_map(|k| k.shape.breaks())
            .collect()
    }

    /// How far past the road edge on `side` the kerbs reach at `s`, metres (0 where
    /// there is none): where the areas, the grass and the land start.
    #[must_use]
    pub fn width_at(&self, side: Side, s: f64) -> f64 {
        self.cross_at(side, s).map_or(0.0, |c| c.width_m)
    }
}

#[cfg(test)]
mod tests;
