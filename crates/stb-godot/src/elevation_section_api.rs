//! The side-on elevation view's data as seen from `GDScript` (T-052): the road's
//! heights along the lap, the element spans, the start line and edits placed by
//! plan distance. Like `lib.rs` this only converts types and runs inside Godot, so
//! the `GDScript` unit tests in `godot/tests/` cover it.

use godot::prelude::*;

use crate::TrackSession;
use crate::glue::outcome;

/// Elevation view queries and edits.
#[godot_api(secondary)]
impl TrackSession {
    /// The road's heights at `count` even steps along the layout, as
    /// `Vector4(distance, left, centre, right)` in metres.
    #[func]
    fn elevation_section(&self, count: i64) -> PackedVector4Array {
        let count = usize::try_from(count).unwrap_or(0);
        self.session
            .elevation_section(count)
            .into_iter()
            .map(|p| {
                Vector4::new(
                    p.s as f32,
                    p.left_m as f32,
                    p.centre_m as f32,
                    p.right_m as f32,
                )
            })
            .collect()
    }

    /// Each element's stretch of the lap as `Vector3(index, start, end)`, metres.
    #[func]
    fn element_spans(&self) -> PackedVector3Array {
        self.session
            .element_spans()
            .into_iter()
            .map(|e| Vector3::new(e.index as f32, e.start_s as f32, e.end_s as f32))
            .collect()
    }

    /// The start line's plan distance, metres, or -1 when the track has none yet.
    #[func]
    fn start_line_s(&self) -> f64 {
        self.session.start_line_s().unwrap_or(-1.0)
    }

    /// `s` wrapped round a circuit or clamped to an open track's ends, metres.
    #[func]
    fn lap_distance(&self, s: f64) -> f64 {
        self.session.lap_distance(s)
    }

    /// Adds an elevation point at plan distance `s`; returns its id, or "" when refused.
    #[func]
    fn add_elevation_at_s(&mut self, s: f64) -> GString {
        self.session
            .add_elevation_at_s(s)
            .map_or_else(|_| GString::new(), |id| GString::from(&id))
    }

    /// Slides point `id` to plan distance `s`. Returns "" or the reason.
    #[func]
    fn slide_elevation_to_s(&mut self, id: GString, s: f64) -> GString {
        outcome(self.session.slide_elevation_to_s(&id.to_string(), s))
    }
}
