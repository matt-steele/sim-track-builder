//! The background photo as seen from `GDScript` (T-015, TRK-13): its frame and image
//! for the map, loading one, the handle drags, the two-point scale, the card's
//! settings, tracing a layout over it (T-147), and the core's limits and handle names
//! for the controls (NFR-18). Like
//! `lib.rs` this only converts types and runs inside Godot, so the `GDScript` unit
//! tests in `godot/tests/` cover it.

use godot::prelude::*;

use stb_core::layout::{MIN_CLICK_SPACING_M, MIN_TRACE_POINTS};
use stb_core::photo::{
    JPEG_QUALITY, MAX_IMAGE_PX, MAX_MARK_DISTANCE_M, MIN_MARK_GAP_M, MIN_OPACITY, RIGHTS_NOTICE,
};

use crate::TrackSession;
use crate::glue::{outcome, points};
use crate::session::{PHOTO_MOVE, PHOTO_SCALE, PHOTO_TURN, PhotoView};

/// A map position as the session takes it.
fn map(at: Vector2) -> [f64; 2] {
    [f64::from(at.x), f64::from(at.y)]
}

/// The photo as `{asset_id, corners, centre, width, rotation_deg, opacity, locked,
/// hidden, has_image}`; `corners` is bottom-left, bottom-right, top-right, top-left.
fn view_dict(v: &PhotoView) -> VarDictionary {
    let mut d = VarDictionary::new();
    d.set("asset_id", &GString::from(&v.asset_id));
    d.set("corners", &points(v.corners.to_vec()));
    d.set("centre", Vector2::new(v.centre[0], v.centre[1]));
    d.set("width", v.width_m);
    d.set("rotation_deg", v.rotation_deg);
    d.set("opacity", v.opacity);
    d.set("locked", v.locked);
    d.set("hidden", v.hidden);
    d.set("has_image", v.has_image);
    d
}

/// Background photo queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// Longest side an added photo is scaled down to, pixels.
    #[func]
    fn photo_max_px() -> i64 {
        i64::from(MAX_IMAGE_PX)
    }

    /// What the user confirms before adding a photo (T-210), word for word.
    #[func]
    fn photo_rights_notice() -> GString {
        GString::from(RIGHTS_NOTICE)
    }

    /// JPEG quality an added photo is re-encoded at, 0 to 1.
    #[func]
    fn photo_jpeg_quality() -> f64 {
        JPEG_QUALITY
    }

    /// The faintest opacity the slider offers, 0 to 1.
    #[func]
    fn photo_min_opacity() -> f64 {
        MIN_OPACITY
    }

    /// Closest together the two scale marks may be, metres.
    #[func]
    fn photo_min_mark_gap() -> f64 {
        MIN_MARK_GAP_M
    }

    /// Longest real distance the two-point scale accepts, metres.
    #[func]
    fn photo_max_mark_distance() -> f64 {
        MAX_MARK_DISTANCE_M
    }

    /// The handle names: `[move, turn, scale]`.
    #[func]
    fn photo_handles() -> PackedStringArray {
        [PHOTO_MOVE, PHOTO_TURN, PHOTO_SCALE]
            .into_iter()
            .map(GString::from)
            .collect()
    }

    /// The photo (see `view_dict`), or an empty dictionary when there is none.
    #[func]
    fn photo_view(&self) -> VarDictionary {
        self.session
            .photo_view()
            .map_or_else(VarDictionary::new, |v| view_dict(&v))
    }

    /// The photo's encoded image bytes, or empty when there are none.
    #[func]
    fn photo_image_bytes(&self) -> PackedByteArray {
        self.session
            .photo_image()
            .map_or_else(PackedByteArray::new, |(_, bytes)| bytes.as_slice().into())
    }

    /// The photo image's media type, such as `image/jpeg`, or "".
    #[func]
    fn photo_media_type(&self) -> GString {
        self.session
            .photo_image()
            .map_or_else(GString::new, |(kind, _)| GString::from(&kind))
    }

    /// Adds (or replaces) the photo from encoded `bytes` of `media_type`, `width` by
    /// `height` pixels. Returns "" or the reason.
    #[func]
    fn load_photo(
        &mut self,
        bytes: PackedByteArray,
        media_type: GString,
        width: i64,
        height: i64,
    ) -> GString {
        let size = (
            u32::try_from(width).unwrap_or(0),
            u32::try_from(height).unwrap_or(0),
        );
        outcome(
            self.session
                .load_photo(&media_type.to_string(), bytes.as_slice(), size),
        )
    }

    /// Removes the photo. Returns "" or the reason.
    #[func]
    fn remove_photo(&mut self) -> GString {
        outcome(self.session.remove_photo())
    }

    /// Starts dragging `handle` from map position `at`. Returns "" or the reason.
    #[func]
    fn begin_photo_drag(&mut self, handle: GString, at: Vector2) -> GString {
        outcome(self.session.begin_photo_drag(&handle.to_string(), map(at)))
    }

    /// Continues the drag to map position `at`. Returns "" or the reason.
    #[func]
    fn drag_photo_to(&mut self, at: Vector2) -> GString {
        outcome(self.session.drag_photo_to(map(at)))
    }

    /// Ends the drag in progress, if any.
    #[func]
    fn end_photo_drag(&mut self) {
        self.session.end_photo_drag();
    }

    /// Replaces the layout with one fitted to the map points `clicks`, in driving order;
    /// `closed` makes a circuit of it. Returns `{error, notice}`: `error` is empty on
    /// success, otherwise the reason; `notice` says what was made.
    #[func]
    fn fit_trace(&mut self, clicks: PackedVector2Array, closed: bool) -> VarDictionary {
        let list: Vec<[f64; 2]> = clicks.as_slice().iter().map(|&at| map(at)).collect();
        let (error, notice) = match self.session.fit_trace(&list, closed) {
            Ok(notice) => (String::new(), notice),
            Err(error) => (error, String::new()),
        };
        let mut d = VarDictionary::new();
        d.set("error", &GString::from(&error));
        d.set("notice", &GString::from(&notice));
        d
    }

    /// Fewest points a trace is fitted from.
    #[func]
    fn trace_min_points() -> i64 {
        MIN_TRACE_POINTS as i64
    }

    /// A trace point closer than this to the one before is ignored, metres.
    #[func]
    fn trace_min_spacing_m() -> f64 {
        MIN_CLICK_SPACING_M
    }

    /// Scales the photo so map positions `a` and `b` are `distance_m` apart, about `a`.
    /// Returns "" or the reason.
    #[func]
    fn scale_photo_by_marks(&mut self, a: Vector2, b: Vector2, distance_m: f64) -> GString {
        outcome(
            self.session
                .scale_photo_by_marks(map(a), map(b), distance_m),
        )
    }

    /// Sets the photo's opacity, 0 to 1. Returns "" or the reason.
    #[func]
    fn set_photo_opacity(&mut self, opacity: f64) -> GString {
        outcome(self.session.set_photo_opacity(opacity))
    }

    /// Locks or unlocks the photo's placement. Returns "" or the reason.
    #[func]
    fn set_photo_locked(&mut self, locked: bool) -> GString {
        outcome(self.session.set_photo_locked(locked))
    }

    /// Hides or shows the photo. Returns "" or the reason.
    #[func]
    fn set_photo_hidden(&mut self, hidden: bool) -> GString {
        outcome(self.session.set_photo_hidden(hidden))
    }
}
