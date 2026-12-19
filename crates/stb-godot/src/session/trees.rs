//! Tree bands in the session (T-043): each band as the map draws it (its outline
//! beside the road, with a handle at each end), the trees it scatters, and picking a
//! band or an end under the pointer. The edits are in `tree_edit.rs`. Map
//! coordinates are metres with x east and y south, as the rest of the preview.

use stb_core::editor::{BandTrees, TreeRule};
use stb_core::layout::{Layout, offset_point};
use stb_core::scenery::{TreeBand, TreeSpecies};
use stb_core::wall::{WallSpan, on_lap};

use super::Session;
use super::line::to_map;
use super::wall::{WALL_END, WALL_HANDLE_SEPARATOR, WALL_START, side_name};

/// Spacing of the points along a band's outline on the map, metres.
pub const BAND_OUTLINE_STEP_M: f64 = 5.0;

/// One tree band as the map and the inspector show it.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeBandView {
    /// Stable id, used for every edit.
    pub id: String,
    /// Its number in the order added, from 1, for labels.
    pub number: usize,
    /// `left` or `right`.
    pub side: &'static str,
    /// Each rule's name ([`TreeRule::name`]) with its value, in inspector order.
    pub rules: Vec<(&'static str, f64)>,
    /// Each species' save name with its weight in the mix, in chooser order.
    pub weights: Vec<(&'static str, f64)>,
    /// The seed that picks its trees.
    pub seed: u32,
    /// Length along the road edge's centreline, metres (0 when it does not fit).
    pub length_m: f64,
    /// Its outline on the map: the near edge in the driving direction, then the far
    /// edge back; empty when it does not fit.
    pub outline: Vec<[f32; 2]>,
    /// Why it does not fit the layout, or empty.
    pub error: String,
}

impl TreeBandView {
    /// The map points of its start and end handles: the middle of the outline's first
    /// and last cross edge. `None` when it does not fit.
    #[must_use]
    pub fn ends(&self) -> Option<([f32; 2], [f32; 2])> {
        let n = self.outline.len();
        if n < 4 {
            return None;
        }
        let mid = |a: [f32; 2], b: [f32; 2]| [f32::midpoint(a[0], b[0]), f32::midpoint(a[1], b[1])];
        let half = n / 2;
        Some((
            mid(self.outline[0], self.outline[n - 1]),
            mid(self.outline[half - 1], self.outline[half]),
        ))
    }
}

/// The outline of `band` over `span`: the near edge, then the far edge back.
fn band_outline(band: &TreeBand, span: WallSpan, layout: &Layout) -> Vec<[f32; 2]> {
    let sign = band.side.sign();
    let (near, far) = (band.from_road_m, band.from_road_m + band.depth_m);
    let edge = |gap_m: f64| -> Vec<[f32; 2]> {
        span.distances(BAND_OUTLINE_STEP_M)
            .into_iter()
            .map(|s| {
                let sample = layout.track_at(on_lap(s, layout));
                let (x, y) = offset_point(&sample.pose, sign * (sample.edge_m(band.side) + gap_m));
                to_map(x, y)
            })
            .collect()
    };
    let mut outline = edge(near);
    outline.extend(edge(far).into_iter().rev());
    outline
}

/// Whether map point `p` is inside `polygon` (even-odd rule).
fn inside(polygon: &[[f32; 2]], p: [f64; 2]) -> bool {
    let mut hit = false;
    let mut j = polygon.len().saturating_sub(1);
    for (i, a) in polygon.iter().enumerate() {
        let (a, b) = (a.map(f64::from), polygon[j].map(f64::from));
        // A crossing of the ray from p towards +x flips the answer.
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            hit = !hit;
        }
        j = i;
    }
    hit
}

impl Session {
    /// The tree species' save names, in chooser order.
    #[must_use]
    pub fn tree_species_names() -> Vec<&'static str> {
        TreeSpecies::ALL.iter().map(|s| s.name()).collect()
    }

    /// The tree species' words, in chooser order.
    #[must_use]
    pub fn tree_species_labels() -> Vec<&'static str> {
        TreeSpecies::ALL.iter().map(|s| s.label()).collect()
    }

    /// The band rules' names, in inspector order.
    #[must_use]
    pub fn tree_rule_names() -> Vec<&'static str> {
        TreeRule::ALL.iter().map(|r| r.name()).collect()
    }

    /// The least and most rule `name` may be, or `None` for an unknown rule.
    #[must_use]
    pub fn tree_rule_range(name: &str) -> Option<(f64, f64)> {
        TreeRule::from_name(name).map(TreeRule::range)
    }

    /// Every tree band, in the order added, as the map draws it.
    #[must_use]
    pub fn tree_bands(&self) -> Vec<TreeBandView> {
        let layout = self.editor.layout();
        self.editor
            .tree_band_spans()
            .into_iter()
            .enumerate()
            .map(|(i, (band, span))| {
                let (outline, length_m, error) = match span {
                    Ok(span) => (
                        band_outline(band, span, layout),
                        span.length_m(),
                        String::new(),
                    ),
                    Err(e) => (Vec::new(), 0.0, e.to_string()),
                };
                TreeBandView {
                    id: band.id.clone(),
                    number: i + 1,
                    side: side_name(band.side),
                    rules: TreeRule::ALL
                        .iter()
                        .map(|r| (r.name(), r.get(band)))
                        .collect(),
                    weights: TreeSpecies::ALL
                        .iter()
                        .map(|s| (s.name(), band.mix.weight(*s)))
                        .collect(),
                    seed: band.seed,
                    length_m,
                    outline,
                    error,
                }
            })
            .collect()
    }

    /// Every band's trees, scattered once per document and kept while it stays the
    /// same, so the map and the 3D preview share one scatter. Empty if the layout
    /// is too degenerate to scatter on.
    #[must_use]
    pub fn band_trees(&self) -> Vec<BandTrees> {
        let doc = self.editor.document();
        self.band_trees.get_or(doc.clone(), |_| {
            self.editor.band_trees().unwrap_or_default()
        })
    }

    /// Every tree's map position, with its species' index in chooser order.
    #[must_use]
    pub fn tree_points(&self) -> (Vec<[f32; 2]>, Vec<u8>) {
        self.band_trees()
            .iter()
            .flat_map(|b| b.trees.iter())
            .map(|t| (to_map(t.at.0, t.at.1), t.species.index() as u8))
            .unzip()
    }

    /// The id of the band whose outline holds map position `at`, the last added if
    /// several do (it is drawn on top).
    #[must_use]
    pub fn tree_band_at(&self, at: [f64; 2]) -> Option<String> {
        self.tree_bands()
            .into_iter()
            .rev()
            .find(|b| inside(&b.outline, at))
            .map(|b| b.id)
    }

    /// The handle id (`t1/start`) of the band end within `radius_m` of map position
    /// `at`, the nearest if several are.
    #[must_use]
    pub fn tree_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        let mut best: Option<(f64, String)> = None;
        for band in self.tree_bands() {
            let Some((start, end)) = band.ends() else {
                continue;
            };
            for (p, end_name) in [(start, WALL_START), (end, WALL_END)] {
                let d = (f64::from(p[0]) - at[0]).hypot(f64::from(p[1]) - at[1]);
                if d <= radius_m && best.as_ref().is_none_or(|(b, _)| d < *b) {
                    best = Some((d, format!("{}{WALL_HANDLE_SEPARATOR}{end_name}", band.id)));
                }
            }
        }
        best.map(|(_, id)| id)
    }
}

#[cfg(test)]
mod tests;
