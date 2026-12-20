//! The pit boxes' settings as card fields (T-281: columns joined them).

use super::{
    ACTIVE_COLUMNS, BOX_LENGTH_RANGE_M, BOX_SPACING_RANGE_M, BOX_WIDTH_RANGE_M, Control,
    DISTANCE_SLIDER_MAX_M, HALF_METRE, METRES, NO_UNIT, Row, SIDES, WHOLE, slider,
};
use crate::scene::MAX_SLOTS;

/// The pit boxes, in card order.
pub(super) fn box_rows() -> Vec<Row> {
    let (spacing, length, width) = (
        &BOX_SPACING_RANGE_M,
        &BOX_LENGTH_RANGE_M,
        &BOX_WIDTH_RANGE_M,
    );
    vec![
        (
            "/boxes/count",
            "Pit boxes",
            slider(1.0, MAX_SLOTS as f64, WHOLE, NO_UNIT),
        ),
        (
            "/boxes/firstM",
            "First box (from body start)",
            slider(0.0, DISTANCE_SLIDER_MAX_M, WHOLE, METRES),
        ),
        (
            "/boxes/spacingM",
            "Row spacing (front to front)",
            slider(*spacing.start(), *spacing.end(), HALF_METRE, METRES),
        ),
        (
            "/markings/boxLengthM",
            "Box length",
            slider(*length.start(), *length.end(), HALF_METRE, METRES),
        ),
        (
            "/markings/boxWidthM",
            "Box width",
            slider(*width.start(), *width.end(), HALF_METRE, METRES),
        ),
        (
            "/boxes/columns",
            "Columns of boxes",
            slider(1.0, ACTIVE_COLUMNS as f64, WHOLE, NO_UNIT),
        ),
        (
            "/boxes/side",
            "Garage side (P1 column)",
            Control::Choice(SIDES),
        ),
    ]
}
