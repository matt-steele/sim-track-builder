//! Files Time Attack is suspected to need. AC's Time Attack mode crashes on our
//! oval in `evaluateTimeFromTrackSpline` while Practice and Race work; the oval
//! lacks these files and Mugello has them. Unconfirmed, so findings are warnings.

use crate::check::{Check, Finding};
use crate::track::{IDEAL_LINE, PIT_LANE, TrackFolder};

/// Suspected prerequisites, each with why it is suspected.
pub const SUSPECTS: [(&str, &str); 2] = [
    (
        PIT_LANE,
        "the AI pit lane; the prime suspect for the Time Attack crash",
    ),
    (
        IDEAL_LINE,
        "the version 3 driving-line spline; Time Attack may evaluate it",
    ),
];

/// Warns about missing Time Attack prerequisites.
pub struct TimeAttack;

impl Check for TimeAttack {
    fn id(&self) -> &'static str {
        "time-attack"
    }

    fn description(&self) -> &'static str {
        "files Time Attack is suspected to need (pit_lane.ai, ideal_line.ai) are present"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Only presence: the ai-lines check validates pit_lane.ai's content.
        SUSPECTS
            .iter()
            .filter(|(path, _)| !track.has(path))
            .map(|(path, why)| Finding::warning(path, format!("missing: {why} (unconfirmed)")))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Fixture;

    #[test]
    fn the_oval_lacks_both_files() {
        // Our export writes neither yet, which is the known Time Attack gap.
        let found = Fixture::oval("oval").run(&TimeAttack);
        assert_eq!(found.len(), 2);
        assert!(found[0].starts_with("warning: ai/pit_lane.ai: missing"));
    }

    #[test]
    fn present_files_pass() {
        // Presence is all this check looks at.
        let fx = Fixture::oval("oval");
        fx.write(PIT_LANE, b"x");
        fx.write(IDEAL_LINE, b"x");
        assert!(fx.run(&TimeAttack).is_empty());
    }
}
