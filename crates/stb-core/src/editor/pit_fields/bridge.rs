//! The bridge's rows of a merge's settings (T-220), kept apart from the merge table.
//! A size of zero leaves that part out.

use super::{HALF_METRE, LINE_STEP_M, METRES, Row, WHOLE, slider};
use crate::pit::{
    ABUTMENT_RANGE_M, DECK_THICKNESS_RANGE_M, PARAPET_HEIGHT_RANGE_M, PIER_SPACING_RANGE_M,
    PIER_WIDTH_RANGE_M, PitEnd,
};

/// The save paths of one merge's bridge settings, in inspector order.
const fn paths(end: PitEnd) -> [&'static str; 5] {
    match end {
        PitEnd::Entry => [
            "/entry/bridge/deckThicknessM",
            "/entry/bridge/parapetHeightM",
            "/entry/bridge/abutmentM",
            "/entry/bridge/pierSpacingM",
            "/entry/bridge/pierWidthM",
        ],
        PitEnd::Exit => [
            "/exit/bridge/deckThicknessM",
            "/exit/bridge/parapetHeightM",
            "/exit/bridge/abutmentM",
            "/exit/bridge/pierSpacingM",
            "/exit/bridge/pierWidthM",
        ],
    }
}

/// The bridge rows of the merge at `end`.
pub(super) fn rows(end: PitEnd) -> Vec<Row> {
    // Each setting's label, range and slider step, in the order of `paths`.
    let table = [
        (
            "Bridge deck thickness (0 = none)",
            &DECK_THICKNESS_RANGE_M,
            LINE_STEP_M,
        ),
        (
            "Bridge parapet height (0 = none)",
            &PARAPET_HEIGHT_RANGE_M,
            LINE_STEP_M,
        ),
        (
            "Bridge abutment thickness (0 = none)",
            &ABUTMENT_RANGE_M,
            HALF_METRE,
        ),
        (
            "Bridge pier spacing (0 = none)",
            &PIER_SPACING_RANGE_M,
            WHOLE,
        ),
        ("Bridge pier width", &PIER_WIDTH_RANGE_M, HALF_METRE),
    ];
    paths(end)
        .into_iter()
        .zip(table)
        .map(|(path, (label, range, step))| {
            (
                path,
                label,
                slider(*range.start(), *range.end(), step, METRES),
            )
        })
        .collect()
}
