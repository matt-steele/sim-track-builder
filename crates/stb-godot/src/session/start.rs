//! The start/finish in the session (T-073): choosing the start straight, dragging its
//! start line, and the line and grid slots the map draws, in map coordinates (metres,
//! x east, y south, as the rest of the preview).

use stb_core::layout::{Layout, LayoutSample, Pose};

use super::{Session, describe_error};

/// One grid slot or pit box as the map draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotView {
    /// Map position of the slot's front centre (where the car's nose stops), metres.
    pub at: [f32; 2],
    /// Unit direction of travel, in map coordinates.
    pub forward: [f32; 2],
}

/// A line across the road as the map draws it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineView {
    /// The line's ends at the left and right road edges, map metres.
    pub ends: [[f32; 2]; 2],
    /// Unit direction of travel at the line, in map coordinates.
    pub forward: [f32; 2],
}

/// The start/finish as the map draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct StartView {
    /// The start line's ends at the left and right road edges, map metres.
    pub line: [[f32; 2]; 2],
    /// Unit direction of travel at the line, in map coordinates.
    pub forward: [f32; 2],
    /// Grid slots that fit.
    pub grid_slots: usize,
    /// Pit boxes that fit.
    pub pit_boxes: usize,
    /// How many slots the full grid has.
    pub full_slots: usize,
    /// Metres of straight the full grid needs.
    pub full_grid_m: f64,
    /// True on a straight the user chose, where the line can be dragged.
    pub chosen: bool,
    /// Each grid slot, pole first.
    pub slots: Vec<SlotView>,
    /// Each pit box beside the road, first box first; empty when a pit lane holds them.
    pub boxes: Vec<SlotView>,
    /// The separate finish line of a point-to-point track (T-071); `None` on a circuit,
    /// where the start line is also the finish.
    pub finish: Option<LineView>,
    /// Grid slot length and width, metres (T-281).
    pub slot_size: [f64; 2],
    /// Length and width of a pit box beside the road, metres (T-281).
    pub box_size: [f64; 2],
}

/// The pose and half width at lap distance `s`, between the nearest samples.
fn pose_at(layout: &Layout, s: f64) -> (Pose, f64) {
    let (x, y) = layout.point_at(s);
    let last = layout.samples.len() - 1;
    let k = ((s / layout.length_m) * last as f64)
        .round()
        .clamp(0.0, last as f64) as usize;
    let sample = layout.samples[k];
    (
        Pose {
            x,
            y,
            heading: sample.pose.heading,
        },
        sample.half_width,
    )
}

/// The map point `lateral` metres left of `pose`.
fn beside(pose: Pose, lateral: f64) -> [f32; 2] {
    // The left normal of heading h (counter-clockwise from east, y north) is (-sin h, cos h).
    let (sin, cos) = pose.heading.sin_cos();
    [
        (pose.x - sin * lateral) as f32,
        -(pose.y + cos * lateral) as f32,
    ]
}

/// The direction of travel at `pose`, in map coordinates.
fn forward(pose: Pose) -> [f32; 2] {
    let (sin, cos) = pose.heading.sin_cos();
    [cos as f32, -sin as f32]
}

/// The line across the road at lap distance `s`, edge to edge.
fn line_across(layout: &Layout, s: f64) -> LineView {
    let (pose, half) = pose_at(layout, s);
    LineView {
        ends: [beside(pose, half), beside(pose, -half)],
        forward: forward(pose),
    }
}

impl Session {
    /// Index of the chosen start/finish straight, or `None` for automatic placement.
    #[must_use]
    pub fn start_element(&self) -> Option<usize> {
        self.editor().document().start_element()
    }

    /// Whether the element at `index` is part of the chosen start/finish straight, which
    /// spans the consecutive straights and gentle kinks around the chosen one.
    #[must_use]
    pub fn in_start_run(&self, index: usize) -> bool {
        self.editor().document().in_start_run(index)
    }

    /// Chooses the straight at `index` as the start/finish, or automatic with `None`.
    ///
    /// # Errors
    /// The reason, as text for the UI (for example, the element is not a straight).
    pub fn set_start_element(&mut self, index: Option<usize>) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_start_element(index, now)
            .map_err(describe_error)
    }

    /// Moves the start line to the point on its straight nearest map point `at`. With no
    /// straight chosen (automatic placement) it first chooses the straight nearest `at`,
    /// in the same undo step, so the line the tool placed can be dragged too (U-22).
    ///
    /// # Errors
    /// The reason, as text for the UI (for example, the nearest element is not a straight).
    pub fn drag_start_line(&mut self, at: [f64; 2]) -> Result<(), String> {
        let layout = self.editor().layout();
        let (x, y) = (at[0], -at[1]);
        let distance = |s: &&LayoutSample| (s.pose.x - x).hypot(s.pose.y - y);
        // Step 1: the straight to slide along: the chosen one, else the one nearest the pointer.
        let chosen = self.editor().document().start_run();
        let run = if let Some(run) = chosen {
            run
        } else {
            let near = layout
                .samples
                .iter()
                .min_by(|a, b| distance(a).total_cmp(&distance(b)))
                .ok_or("the track has no elements")?;
            self.editor().document().run_around(near.element)
        };
        // Step 2: the nearest centreline sample within the straight (all of its elements,
        // kinks included) gives the distance along it.
        let nearest = layout
            .samples
            .iter()
            .filter(|s| run.contains(s.element))
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .map_or(0.0, |s| s.s);
        let along = self.editor().along_run(run, nearest);
        // Step 3: slide the line, choosing the straight first when it was automatic.
        let now = self.now();
        if chosen.is_some() {
            self.editor.set_start_line(along, now)
        } else {
            self.editor.place_start(run.first, along, now)
        }
        .map_err(describe_error)
    }

    /// The start/finish to draw, or `None` when there is none yet.
    #[must_use]
    pub fn start_view(&self) -> Option<StartView> {
        let marks = self.editor().start_marks()?;
        let layout = self.editor().layout();
        let line = line_across(layout, marks.line_s);
        // Slots and boxes are both a lap distance and a sideways offset.
        let place = |&(s, lateral): &(f64, f64)| {
            let (slot_pose, _) = pose_at(layout, s);
            SlotView {
                at: beside(slot_pose, lateral),
                forward: forward(slot_pose),
            }
        };
        let shape = &self.editor().document().grid().shape;
        Some(StartView {
            line: line.ends,
            forward: line.forward,
            grid_slots: marks.markers.grid_slots,
            pit_boxes: self.pit_box_count().unwrap_or(marks.markers.pit_boxes),
            full_slots: self.editor().document().wanted_markers().grid_slots,
            full_grid_m: marks.full_grid_m,
            chosen: marks.chosen,
            slots: marks.slots.iter().map(place).collect(),
            boxes: marks.boxes.iter().map(place).collect(),
            finish: marks.finish_s.map(|s| line_across(layout, s)),
            slot_size: [shape.slot_length_m, shape.slot_width_m],
            box_size: [shape.box_length_m, shape.box_width_m],
        })
    }
}

impl Session {
    /// The boxes on the pit lane, when the track has one that builds; they replace the
    /// boxes beside the straight (T-039).
    fn pit_box_count(&self) -> Option<usize> {
        Some(self.editor().pit_shape()?.ok()?.boxes.len())
    }
}

#[cfg(test)]
mod tests;
