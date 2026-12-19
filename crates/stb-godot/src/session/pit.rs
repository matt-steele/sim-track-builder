//! The pit lane in the session (T-039): what the map draws (the lane, its boxes,
//! limiter and warnings) and its handles: the entry and exit merges, the body's
//! start and the blend points. Map coordinates are metres, x east and y south.

use stb_core::layout::{Pose, offset_point};
use stb_core::pit::{
    ALONG_RANGE, BLEND_OFFSET_RANGE_M, BlendEnds, PitEnd, PitLaneSpec, PitShape, Side,
    beside_track, blend_ends, box_corners, locate_on_blend, merge_tip_half_m, pushed, station_of,
};

use super::line::{to_map, to_plan};
use super::{Session, describe_error};

/// Handle id of the entry merge; its blend points are `entry/<id>`.
pub const ENTRY_HANDLE: &str = "entry";
/// Handle id of the exit merge; its blend points are `exit/<id>`.
pub const EXIT_HANDLE: &str = "exit";
/// Handle id of the body's start.
pub const BODY_HANDLE: &str = "body";
/// Handle id of where the entry road meets the pit area; drag it across the area to set
/// the road's offset there (T-135).
pub const ENTRY_AREA_HANDLE: &str = "entry_area";
/// Handle id of where the exit road leaves the pit area.
pub const EXIT_AREA_HANDLE: &str = "exit_area";
/// Separates a blend's end from a blend point's id in a handle id.
const BLEND_SEPARATOR: char = '/';
/// How far along the road from the pit area an area handle sits, metres, so it is
/// never under the body's start handle.
pub const AREA_HANDLE_SETBACK_M: f64 = 8.0;
/// A click further than this from both blends adds no blend point, metres.
pub const BLEND_ADD_RADIUS_M: f64 = 15.0;

/// The built pit lane as the map draws it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PitView {
    /// The lane's centreline, entry merge to exit merge.
    pub centre: Vec<[f32; 2]>,
    /// The lane's left and right edges.
    pub left: Vec<[f32; 2]>,
    /// See `left`.
    pub right: Vec<[f32; 2]>,
    /// Where each box's car parks.
    pub boxes: Vec<[f32; 2]>,
    /// The rectangle each box covers, at the box length and width (T-280): four corners round.
    pub box_rects: Vec<[[f32; 2]; 4]>,
    /// The limiter's start and end, each as a line across the lane `[left, right]`.
    pub limiter: [[[f32; 2]; 2]; 2],
    /// A line across the lane at the start of each body element.
    pub element_starts: Vec<[[f32; 2]; 2]>,
    /// Warnings, as text for the UI.
    pub warnings: Vec<String>,
    /// Boxes asked for.
    pub boxes_wanted: usize,
    /// True when the lane exports as drawn: it holds a box, and where it crosses the
    /// track its ramps have room (T-086). The map draws a lane that does not as a warning.
    pub can_export: bool,
}

/// One pit lane handle as the map draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct PitHandleView {
    /// Stable id: `entry`, `exit`, `body`, `entry_area`, `exit_area`, or `entry/n1` and the like for blend points.
    pub id: String,
    /// What it is: `merge`, `body`, `area` or `blend`.
    pub kind: &'static str,
    /// Map position, metres.
    pub at: [f32; 2],
}

/// The pit end named `name` (`entry` or `exit`).
///
/// # Errors
/// Any other name, as text for the UI.
pub fn pit_end(name: &str) -> Result<PitEnd, String> {
    match name {
        ENTRY_HANDLE => Ok(PitEnd::Entry),
        EXIT_HANDLE => Ok(PitEnd::Exit),
        other => Err(format!("the pit lane has no end `{other}`")),
    }
}

/// The side a signed offset (positive left) lies on.
pub(super) fn side_of(offset_m: f64) -> Side {
    if offset_m >= 0.0 {
        Side::Left
    } else {
        Side::Right
    }
}

/// The side a dragged merge takes with the pointer `offset_m` from the centreline
/// (positive left) on a road `road_half_m` wide each side: it keeps `current` while the
/// pointer is on the road or beside it on that side, and crosses only once the pointer
/// is past the far edge, so sliding a merge along the road never flips it (T-155).
pub(super) fn merge_side(current: Side, offset_m: f64, road_half_m: f64) -> Side {
    let pointer = side_of(offset_m);
    if pointer != current && offset_m.abs() > road_half_m {
        pointer
    } else {
        current
    }
}

/// The line across the lane at distance `s`, `[left edge, right edge]`.
fn across(shape: &PitShape, s: f64) -> [[f32; 2]; 2] {
    let at = shape.sample_at(s);
    [at.half_width, -at.half_width].map(|offset| {
        let (x, y) = offset_point(&at.pose, offset);
        to_map(x, y)
    })
}

/// The map view of a built lane asking for `wanted` boxes of `(length_m, width_m)`.
fn view_of(shape: &PitShape, wanted: usize, (length_m, width_m): (f64, f64)) -> PitView {
    let edge = |sign: f64| -> Vec<[f32; 2]> {
        shape
            .samples
            .iter()
            .map(|p| {
                let (x, y) = offset_point(&p.pose, sign * p.half_width);
                to_map(x, y)
            })
            .collect()
    };
    PitView {
        centre: shape
            .samples
            .iter()
            .map(|p| to_map(p.pose.x, p.pose.y))
            .collect(),
        left: edge(1.0),
        right: edge(-1.0),
        boxes: shape
            .boxes
            .iter()
            .map(|b| to_map(b.pose.x, b.pose.y))
            .collect(),
        box_rects: shape
            .boxes
            .iter()
            .map(|b| box_corners(&b.pose, length_m, width_m).map(|(x, y)| to_map(x, y)))
            .collect(),
        limiter: [
            across(shape, shape.limiter.0),
            across(shape, shape.limiter.1),
        ],
        element_starts: shape
            .element_starts
            .iter()
            .map(|s| across(shape, *s))
            .collect(),
        warnings: shape.warnings.iter().map(ToString::to_string).collect(),
        boxes_wanted: wanted,
        can_export: shape.can_export(),
    }
}

impl Session {
    /// The pit lane as the 3D preview draws it (`Editor::pit_scene`), worked out once
    /// per change to the document: building it costs about 12 ms on Laguna Seca, and
    /// the preview asks on every redraw, mostly after edits that leave the lane alone.
    #[must_use]
    pub fn pit_scene(&self) -> Option<stb_core::scene::PitScene> {
        let doc = self.editor.document();
        self.pit_scene
            .get_or(doc.clone(), |_| self.editor.pit_scene())
    }

    /// The pit lane, if the track has one.
    fn pit_spec(&self) -> Option<&PitLaneSpec> {
        self.editor.document().pit_lane()
    }

    /// True when the track has a pit lane.
    #[must_use]
    pub fn has_pit_lane(&self) -> bool {
        self.pit_spec().is_some()
    }

    /// The pit lane as the map draws it, `None` without one, or the reason it does not build.
    #[must_use]
    pub fn pit_view(&self) -> Option<Result<PitView, String>> {
        let spec = self.pit_spec()?;
        let wanted = spec.boxes.count;
        let size = (spec.markings.box_length_m, spec.markings.box_width_m);
        let shape = self.editor.pit_shape()?;
        Some(
            shape
                .map(|s| view_of(&s, wanted, size))
                .map_err(describe_error),
        )
    }

    /// Both blends' ends, when the track has a pit lane that builds.
    pub(super) fn pit_blend_ends(&self) -> Option<BlendEnds> {
        let doc = self.editor.document();
        blend_ends(doc.pit_lane()?, doc.ids(), self.editor.layout()).ok()
    }

    /// Every pit lane handle: both merges, the body's start, then each blend's points.
    #[must_use]
    pub fn pit_handles(&self) -> Vec<PitHandleView> {
        let (Some(spec), Some(ends)) = (self.pit_spec(), self.pit_blend_ends()) else {
            return Vec::new();
        };
        let (doc, track) = (self.editor.document(), self.editor.layout());
        let handle = |id: String, kind, x: f64, y: f64| PitHandleView {
            id,
            kind,
            at: to_map(x, y),
        };
        let mut list = Vec::new();
        for (end, id, area_id, lane_pose) in [
            (PitEnd::Entry, ENTRY_HANDLE, ENTRY_AREA_HANDLE, ends.entry.1),
            (PitEnd::Exit, EXIT_HANDLE, EXIT_AREA_HANDLE, ends.exit.0),
        ] {
            let merge = spec.merge(end);
            // Where the road meets the pit area, `area_offset_m` off the area's centre,
            // set back along the road so it does not sit on the body's handle.
            let (x, y) = area_handle_spot(&lane_pose, end);
            list.push(handle(area_id.to_owned(), "area", x, y));
            // The merge sits the tip's half width outside the track edge, as the lane does there.
            let half = merge_tip_half_m(merge);
            if let Some(s) = station_of(&merge.at, doc.ids(), track) {
                let at = beside_track(track, s, merge.at.side, half);
                list.push(handle(id.to_owned(), "merge", at.x, at.y));
            }
            if end == PitEnd::Entry {
                // The body starts on the area's centre: undo the road's offset.
                let (x, y) = offset_point(&lane_pose, -merge.area_offset_m);
                list.push(handle(BODY_HANDLE.to_owned(), "body", x, y));
            }
        }
        for end in [PitEnd::Entry, PitEnd::Exit] {
            let (from, to) = ends.of(end);
            let name = if end == PitEnd::Entry {
                ENTRY_HANDLE
            } else {
                EXIT_HANDLE
            };
            for point in &spec.merge(end).points {
                let (x, y) = pushed(from, to, point);
                list.push(handle(
                    format!("{name}{BLEND_SEPARATOR}{}", point.id),
                    "blend",
                    x,
                    y,
                ));
            }
        }
        list
    }

    /// The id of the pit handle nearest map position `at`, if one is within `radius_m`.
    #[must_use]
    pub fn pit_handle_at(&self, at: [f64; 2], radius_m: f64) -> Option<String> {
        let distance =
            |h: &PitHandleView| (f64::from(h.at[0]) - at[0]).hypot(f64::from(h.at[1]) - at[1]);
        self.pit_handles()
            .into_iter()
            .map(|h| (distance(&h), h))
            .filter(|(d, _)| *d <= radius_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, h)| h.id)
    }

    /// The blend point a map position stands for on the blend at `end`, held in range.
    pub(super) fn blend_spot(&self, end: PitEnd, at: [f64; 2]) -> Option<(f64, f64)> {
        let (from, to) = self.pit_blend_ends()?.of(end);
        let (along, offset) = locate_on_blend(from, to, to_plan(at));
        let clamp = |v: f64, r: &std::ops::RangeInclusive<f64>| v.clamp(*r.start(), *r.end());
        Some((
            clamp(along, &ALONG_RANGE),
            clamp(offset, &BLEND_OFFSET_RANGE_M),
        ))
    }
}

/// Where the area handle of `end` sits: on the blend's end pose `lane_pose`, moved back
/// along the road ([`AREA_HANDLE_SETBACK_M`]) into the entry blend, or on into the exit's.
fn area_handle_spot(lane_pose: &Pose, end: PitEnd) -> (f64, f64) {
    let along = match end {
        PitEnd::Entry => -AREA_HANDLE_SETBACK_M,
        PitEnd::Exit => AREA_HANDLE_SETBACK_M,
    };
    (
        lane_pose.x + along * lane_pose.heading.cos(),
        lane_pose.y + along * lane_pose.heading.sin(),
    )
}

/// The pit end an area handle `id` (`entry_area` or `exit_area`) belongs to, if it is one.
pub(super) fn area_handle_end(id: &str) -> Option<PitEnd> {
    match id {
        ENTRY_AREA_HANDLE => Some(PitEnd::Entry),
        EXIT_AREA_HANDLE => Some(PitEnd::Exit),
        _ => None,
    }
}

/// Half the lane's width where the blend at `end` meets the body.
pub(super) fn lane_half_width(spec: &PitLaneSpec, end: PitEnd) -> f64 {
    let element = match end {
        PitEnd::Entry => spec.elements.first(),
        PitEnd::Exit => spec.elements.last(),
    };
    element.map_or(0.0, |e| e.spec.width_m() / 2.0)
}

#[cfg(test)]
mod tests;
