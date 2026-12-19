//! Kerbs as the UI sees and edits them (T-020): each kerb's strip on the map (inner
//! and outer edge lines, tapering at the ends), its ends, width, height, profile and
//! side; picking one under the pointer; and the edits, each an undo step with drags
//! merged.

use stb_core::editor::KerbEnd;
use stb_core::ground::{locate, locate_side};
use stb_core::kerb::{Kerb, KerbBands, KerbColours, KerbProfile, KerbSpan, ProfilePoint, Ribs};
use stb_core::layout::{Layout, Station, offset_point, station_at, station_s};
use stb_core::pit::Side;

use super::line::{to_map, to_plan};
use super::{Session, describe_error};

/// Half the length of a kerb added on the map, metres, either side of the click.
pub const NEW_KERB_HALF_M: f64 = 10.0;
/// Spacing of the points along a kerb's outline on the map, metres: one per stripe.
pub const OUTLINE_STEP_M: f64 = 1.0;

/// One kerb for the map and the inspector.
#[derive(Debug, Clone, PartialEq)]
pub struct KerbView {
    /// The kerb's id.
    pub id: String,
    /// 1-based number in the order the kerbs were added, for labels.
    pub number: usize,
    /// 1-based number of the element the kerb starts on, for labels (U-13).
    pub element: usize,
    /// Which edge: `left` or `right`.
    pub side: &'static str,
    /// Its profile's save name.
    pub profile: &'static str,
    /// Full width, metres.
    pub width_m: f64,
    /// Highest rise, metres.
    pub height_m: f64,
    /// Length along the centreline, metres.
    pub length_m: f64,
    /// Its profile's points as `[across, rise]` (0 to 1 each), edges left out.
    pub points: Vec<[f32; 2]>,
    /// Its ribs as `[height, width, spacing]` metres, when it has them.
    pub ribs: Option<[f64; 3]>,
    /// Its colours (the default red and white when it has none) and band length, metres.
    pub colours: Vec<[u8; 3]>,
    /// How long each colour's band is, metres.
    pub band_m: f64,
    /// Whether the kerb has colours of its own rather than the default.
    pub custom_colours: bool,
    /// Map points along its inner edge, every [`OUTLINE_STEP_M`].
    pub inner: Vec<[f32; 2]>,
    /// Map points along the road edge beside it, matching `inner` one for one.
    pub outer: Vec<[f32; 2]>,
}

/// The save name of `side`.
#[must_use]
pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Left => "left",
        Side::Right => "right",
    }
}

/// The 1-based number of the element `station` sits on, or 0 when it is on none.
fn element_number(station: &Station, ids: &[String]) -> usize {
    ids.iter()
        .position(|id| *id == station.element)
        .map_or(0, |index| index + 1)
}

/// The side saved as `name`.
fn side_of(name: &str) -> Result<Side, String> {
    match name {
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        _ => Err(format!("unknown side `{name}`")),
    }
}

/// The profile saved as `name`.
fn profile_of(name: &str) -> Result<KerbProfile, String> {
    KerbProfile::from_name(name).ok_or_else(|| format!("unknown kerb profile `{name}`"))
}

/// `kerb`'s colours, or the default red and white.
fn colours_of(kerb: &Kerb) -> KerbColours {
    kerb.look.colours.clone().unwrap_or_default()
}

/// The station `s` metres along `layout`, wrapped onto a circuit or held to an open section.
fn station(s: f64, ids: &[String], layout: &Layout) -> Result<Station, String> {
    let s = if layout.closed {
        s.rem_euclid(layout.length_m)
    } else {
        s.clamp(0.0, layout.length_m)
    };
    station_at(s, ids, layout).ok_or_else(|| "the track has no elements".to_owned())
}

/// The inner (road edge) and outer edge lines of `span` on `layout`, as map points:
/// a kerb runs from the road edge outward by its width.
fn outline(span: &KerbSpan, bands: &KerbBands, layout: &Layout) -> (Vec<[f32; 2]>, Vec<[f32; 2]>) {
    // One point per step, plus the end itself.
    let steps = (span.length_m / OUTLINE_STEP_M).ceil().max(1.0) as usize;
    let (mut inner, mut outer) = (Vec::with_capacity(steps + 1), Vec::with_capacity(steps + 1));
    for k in 0..=steps {
        let s = span.start_s + span.length_m * k as f64 / steps as f64;
        let at = if layout.closed {
            s.rem_euclid(layout.length_m)
        } else {
            s
        };
        let sample = layout.track_at(at);
        let width = span.width_at(at, bands.lap_m, bands.closed);
        let sign = span.side.sign();
        let (ix, iy) = offset_point(&sample.pose, sign * sample.edge_m(span.side));
        let (ox, oy) = offset_point(&sample.pose, sign * (sample.edge_m(span.side) + width));
        inner.push(to_map(ix, iy));
        outer.push(to_map(ox, oy));
    }
    (inner, outer)
}

impl Session {
    /// Every kerb that fits the layout, in the order added. A kerb that does not fit
    /// (on an open section, one that runs backwards) is left out of the list.
    #[must_use]
    pub fn kerb_views(&self) -> Vec<KerbView> {
        let Ok(bands) = self.editor.kerb_bands() else {
            return Vec::new();
        };
        let layout = self.editor.layout();
        let doc = self.editor.document();
        let kerbs = doc.kerbs();
        kerbs
            .iter()
            .zip(&bands.spans)
            .enumerate()
            .map(|(i, (kerb, span))| {
                let (inner, outer) = outline(span, &bands, layout);
                KerbView {
                    id: kerb.id.clone(),
                    number: i + 1,
                    element: element_number(&kerb.start, doc.ids()),
                    side: side_name(kerb.side),
                    profile: kerb.profile.name(),
                    width_m: kerb.width_m,
                    height_m: kerb.height_m,
                    length_m: span.length_m,
                    points: kerb
                        .shape()
                        .points()
                        .iter()
                        .map(|p| [p.t as f32, p.rise as f32])
                        .collect(),
                    ribs: kerb.look.ribs.map(|r| [r.height_m, r.width_m, r.spacing_m]),
                    colours: colours_of(kerb).colours,
                    band_m: colours_of(kerb).band_m,
                    custom_colours: kerb.look.colours.is_some(),
                    inner,
                    outer,
                }
            })
            .collect()
    }

    /// The id of the kerb under map position `at`, allowing `reach_m` of slack round its
    /// strip; the widest wins where kerbs overlap.
    #[must_use]
    pub fn kerb_at(&self, at: [f64; 2], reach_m: f64) -> Option<String> {
        let bands = self.editor.kerb_bands().ok()?;
        let layout = self.editor.layout();
        let (side, place) = locate_side(layout, to_plan(at));
        self.editor
            .document()
            .kerbs()
            .iter()
            .zip(&bands.spans)
            .filter(|(_, span)| span.side == side)
            .map(|(k, span)| (k, span.width_at(place.s, bands.lap_m, bands.closed)))
            // The strip runs from the road edge (out 0) out to the kerb's width.
            .filter(|(_, w)| *w > 0.0 && place.out_m >= -reach_m && place.out_m <= w + reach_m)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k.id.clone())
    }

    /// Kerb `id`, or the error naming it.
    fn kerb_or_error(&self, id: &str) -> Result<&Kerb, String> {
        self.editor
            .document()
            .kerbs()
            .iter()
            .find(|k| k.id == id)
            .ok_or_else(|| format!("there is no kerb `{id}`"))
    }

    /// Replaces every kerb with the defaults for the current corners; returns how many.
    ///
    /// # Errors
    /// A refused edit, as text.
    pub fn place_default_kerbs(&mut self) -> Result<usize, String> {
        let now = self.now();
        self.editor.place_default_kerbs(now).map_err(describe_error)
    }

    /// Adds a kerb on the edge nearer map position `at`, [`NEW_KERB_HALF_M`] either side
    /// of the click; returns its id.
    ///
    /// # Errors
    /// A refused edit (too many kerbs), as text.
    pub fn add_kerb_at(&mut self, at: [f64; 2]) -> Result<String, String> {
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let (side, place) = locate_side(layout, to_plan(at));
        let start = station(place.s - NEW_KERB_HALF_M, doc.ids(), layout)?;
        let end = station(place.s + NEW_KERB_HALF_M, doc.ids(), layout)?;
        let now = self.now();
        self.editor
            .add_kerb(side, (start, end), now)
            .map_err(describe_error)
    }

    /// Drags kerb `id`'s start (`at_start`) or end to the place on its edge nearest map
    /// position `at`, searching near where that end is now. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn move_kerb_end(&mut self, id: &str, at_start: bool, at: [f64; 2]) -> Result<(), String> {
        let kerb = self.kerb_or_error(id)?;
        let (doc, layout) = (self.editor.document(), self.editor.layout());
        let current = if at_start { &kerb.start } else { &kerb.end };
        let near = station_s(current, doc.ids(), layout);
        let place = locate(layout, kerb.side, to_plan(at), near);
        let to = station(place.s, doc.ids(), layout)?;
        let end = if at_start {
            KerbEnd::Start
        } else {
            KerbEnd::End
        };
        let id = id.to_owned();
        let now = self.now();
        self.editor
            .move_kerb_end(&id, end, to, now)
            .map_err(describe_error)
    }

    /// Sets kerb `id`'s width, metres. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a width out of range, as text.
    pub fn set_kerb_width(&mut self, id: &str, width_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_kerb_width(id, width_m, now)
            .map_err(describe_error)
    }

    /// Sets kerb `id`'s height, metres. One drag is one undo step.
    ///
    /// # Errors
    /// An unknown id or a height out of range, as text.
    pub fn set_kerb_height(&mut self, id: &str, height_m: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_kerb_height(id, height_m, now)
            .map_err(describe_error)
    }

    /// Sets kerb `id`'s profile by its save name.
    ///
    /// # Errors
    /// An unknown id or profile, as text.
    pub fn set_kerb_profile(&mut self, id: &str, name: &str) -> Result<(), String> {
        let profile = profile_of(name)?;
        let now = self.now();
        self.editor
            .set_kerb_profile(id, profile, now)
            .map_err(describe_error)
    }

    /// Sets the points of kerb `id`'s profile, `[across, rise]` each (0 to 1), in any
    /// order; the profile becomes custom.
    ///
    /// # Errors
    /// An unknown id or points out of range, as text.
    pub fn set_kerb_points(&mut self, id: &str, points: &[[f64; 2]]) -> Result<(), String> {
        let mut list: Vec<ProfilePoint> = points
            .iter()
            .map(|&[t, rise]| ProfilePoint { t, rise })
            .collect();
        list.sort_by(|a, b| a.t.total_cmp(&b.t));
        let now = self.now();
        self.editor
            .set_kerb_points(id, list, now)
            .map_err(describe_error)
    }

    /// Gives kerb `id` ribs of `[height, width, spacing]` metres, or none.
    ///
    /// # Errors
    /// An unknown id or numbers out of range, as text.
    pub fn set_kerb_ribs(&mut self, id: &str, ribs: Option<[f64; 3]>) -> Result<(), String> {
        let ribs = ribs.map(|[height_m, width_m, spacing_m]| Ribs {
            height_m,
            width_m,
            spacing_m,
        });
        let now = self.now();
        self.editor
            .set_kerb_ribs(id, ribs, now)
            .map_err(describe_error)
    }

    /// Gives kerb `id` its own repeating colours and band length, or (`None`) the red
    /// and white default.
    ///
    /// # Errors
    /// An unknown id, a pattern out of range or too many different patterns, as text.
    pub fn set_kerb_colours(
        &mut self,
        id: &str,
        colours: Option<(Vec<[u8; 3]>, f64)>,
    ) -> Result<(), String> {
        let colours = colours.map(|(colours, band_m)| KerbColours { colours, band_m });
        let now = self.now();
        self.editor
            .set_kerb_colours(id, colours, now)
            .map_err(describe_error)
    }

    /// Moves kerb `id` to the `left` or `right` edge.
    ///
    /// # Errors
    /// An unknown id or side, as text.
    pub fn set_kerb_side(&mut self, id: &str, name: &str) -> Result<(), String> {
        let side = side_of(name)?;
        let now = self.now();
        self.editor
            .set_kerb_side(id, side, now)
            .map_err(describe_error)
    }

    /// Removes kerb `id`.
    ///
    /// # Errors
    /// An unknown id, as text.
    pub fn remove_kerb(&mut self, id: &str) -> Result<(), String> {
        let now = self.now();
        self.editor.remove_kerb(id, now).map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
