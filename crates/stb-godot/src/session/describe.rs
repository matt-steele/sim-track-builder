//! Words for the UI: a one-line summary of each element for the element list, and
//! the layout's lap and loop state for the status line.

use stb_core::editor::LENGTH_FIELD;
use stb_core::layout::{ElementSpec, TurnDirection, default_corner_radius, effective_length_m};

use super::Session;

/// Added to the start/finish straight's summary in the element list.
pub const START_MARK: &str = " · start/finish";

/// One element in a few words, e.g. `Corner · right 120° · R 25 m`.
#[must_use]
pub fn summary(element: &ElementSpec) -> String {
    let length = effective_length_m(element);
    match element {
        ElementSpec::Straight(_) => format!("Straight · {length:.0} m"),
        ElementSpec::Corner(c) => {
            let side = if c.direction == TurnDirection::Left {
                "left"
            } else {
                "right"
            };
            format!(
                "Corner · {side} {:.0}° · R {:.0} m",
                c.turn_deg,
                default_corner_radius(c)
            )
        }
    }
}

/// The layout's loop state, for the loop button and status line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LoopState {
    /// True when the user asked for a closed circuit.
    pub wanted: bool,
    /// True when the layout is a closed circuit now (wanted, and the ends meet).
    pub closed: bool,
    /// True when the ends are close enough to close.
    pub can_close: bool,
    /// Distance between the ends, metres (0 when closed).
    pub gap_m: f64,
    /// How far the end's heading is from the start's, degrees (0 when closed).
    pub gap_deg: f64,
}

impl Session {
    /// Summary of the element at `index`, empty past the end. Every element of the chosen
    /// start/finish straight says so.
    #[must_use]
    pub fn summary(&self, index: usize) -> String {
        let text = self
            .editor()
            .document()
            .element(index)
            .map(summary)
            .unwrap_or_default();
        // A named corner leads with its name.
        let text = match self.editor().document().corner_name(index) {
            Some(name) => format!("{name} · {text}"),
            None => text,
        };
        if self.editor().document().in_start_run(index) {
            format!("{text}{START_MARK}")
        } else {
            text
        }
    }

    /// Lap length, or open length, metres.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.editor().layout().length_m
    }

    /// The loop state.
    #[must_use]
    pub fn loop_state(&self) -> LoopState {
        let layout = self.editor().layout();
        let gap = layout.loop_gap();
        LoopState {
            wanted: self.editor().document().track().closed,
            closed: layout.closed,
            can_close: gap.can_close(),
            gap_m: gap.distance_m,
            gap_deg: gap.heading_rad.abs().to_degrees(),
        }
    }

    /// True when the layout is a point-to-point (A-to-B) track (T-071).
    #[must_use]
    pub fn is_point_to_point(&self) -> bool {
        self.editor().document().is_point_to_point()
    }

    /// Why this point-to-point track cannot be exported yet (its ends meet, or it has
    /// a pit lane), or an empty string when it can or it is a circuit.
    #[must_use]
    pub fn point_to_point_problem(&self) -> &'static str {
        self.editor().point_to_point_refusal().unwrap_or_default()
    }

    /// The layout's rotation, degrees counter-clockwise.
    #[must_use]
    pub fn rotation_deg(&self) -> f64 {
        self.editor()
            .document()
            .track()
            .rotation_rad
            .unwrap_or(0.0)
            .to_degrees()
    }

    /// The document's name, empty when it has none.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.editor().document().meta().name
    }

    /// The save name of the optional length field, for the UI's "auto" control.
    #[must_use]
    pub fn length_field() -> &'static str {
        LENGTH_FIELD
    }
}

#[cfg(test)]
mod tests;
