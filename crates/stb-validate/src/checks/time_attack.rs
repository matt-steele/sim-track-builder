//! Files AC's hotlap challenge (Time Attack) needs. Without `data/ideal_line.ai` it
//! crashes while it sets up, in `evaluateTimeFromTrackSpline`, on circuits and
//! point-to-point tracks alike; with it and the checkpoints in `data/overlays.ini` it
//! loads (Matt's AC tests, 17 Dec, T-193). Those two are errors. `ai/pit_lane.ai` is
//! still only suspected, so it stays a warning.

use crate::check::{Check, Finding};
use crate::track::{IDEAL_LINE, OVERLAYS_INI, PIT_LANE, TrackFolder};

/// Files whose absence crashes Time Attack, each with what it is.
pub const REQUIRED: [(&str, &str); 2] = [
    (OVERLAYS_INI, "the Time Attack checkpoints"),
    (
        IDEAL_LINE,
        "the line Time Attack times against; without it Time Attack crashes",
    ),
];

/// Files Time Attack may need, each with what it is.
pub const SUSPECTS: [(&str, &str); 1] = [(PIT_LANE, "the AI pit lane; Time Attack may need it")];

/// Reports missing Time Attack files: errors for the required, warnings for the suspected.
pub struct TimeAttack;

impl Check for TimeAttack {
    fn id(&self) -> &'static str {
        "time-attack"
    }

    fn description(&self) -> &'static str {
        "files Time Attack needs (overlays.ini, ideal_line.ai, and maybe pit_lane.ai) are present"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Only presence: AC itself is the judge of their content.
        let missing =
            |list: &'static [(&str, &str)]| list.iter().filter(move |(path, _)| !track.has(path));
        let errors =
            missing(&REQUIRED).map(|(path, why)| Finding::error(path, format!("missing: {why}")));
        let warnings = missing(&SUSPECTS)
            .map(|(path, why)| Finding::warning(path, format!("missing: {why} (unconfirmed)")));
        errors.chain(warnings).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    #[test]
    fn the_oval_has_the_required_files_but_no_pit_lane() {
        // Every export writes the checkpoints and the ideal line; the oval has no pit lane.
        let found = Fixture::oval("oval").run(&TimeAttack);
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("warning: ai/pit_lane.ai: missing"));
    }

    #[test]
    fn missing_required_files_are_errors() {
        // Without them Time Attack crashes, so each is an error.
        let fx = Fixture::oval("oval");
        fx.remove(OVERLAYS_INI);
        fx.remove(IDEAL_LINE);
        let errors = fx.errors(&TimeAttack);
        assert_eq!(errors.len(), 2);
        assert!(errors[1].starts_with("error: data/ideal_line.ai: missing"));
    }

    #[test]
    fn present_files_pass() {
        // Presence is all this check looks at.
        let fx = Fixture::oval("oval");
        fx.write(PIT_LANE, b"x");
        assert!(fx.run(&TimeAttack).is_empty());
    }
}
