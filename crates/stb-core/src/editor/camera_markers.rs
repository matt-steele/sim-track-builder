//! The markers along the racing line camera path (STBG-24): the start line, each sector
//! line and the start of each named corner, so the scrub bar shows where the timing and
//! the corner names fall.

use super::state::Editor;
use crate::camera_path::{Marker, MarkerKind};

/// The label of the start line marker.
const START_LABEL: &str = "S/F";
/// The prefix of a sector line's label; the line's number follows ("S1").
const SECTOR_LABEL_PREFIX: &str = "S";
/// The plan distance the markers' lap shares are counted from: the start of the layout.
const ORIGIN_S: f64 = 0.0;

impl Editor {
    /// The racing line's markers, in order along the line: the start line, then each sector
    /// line (numbered in lap order) and each named corner's start. A place the line does not
    /// reach is left out.
    #[must_use]
    pub fn racing_line_markers(&self) -> Vec<Marker> {
        let lap_m = self.layout().length_m;
        // Step 1: the places, each as a share of the lap with its kind and label.
        let sectors = self
            .sector_fractions(ORIGIN_S)
            .into_iter()
            .enumerate()
            .map(|(i, share)| {
                (
                    share,
                    MarkerKind::Sector,
                    format!("{SECTOR_LABEL_PREFIX}{}", i + 1),
                )
            });
        let corners = self
            .lap_sections(ORIGIN_S)
            .into_iter()
            .map(|c| (c.start, MarkerKind::Corner, c.text));
        // Step 2: put each on the line, after the start line marker.
        let start = Marker {
            s: 0.0,
            kind: MarkerKind::StartFinish,
            label: START_LABEL.to_owned(),
        };
        let mut markers = vec![start];
        markers.extend(sectors.chain(corners).filter_map(|(share, kind, label)| {
            let s = self.line_distance_at(share * lap_m)?;
            Some(Marker { s, kind, label })
        }));
        markers.sort_by(|a, b| a.s.total_cmp(&b.s));
        markers
    }
}

#[cfg(test)]
mod tests;
