//! Files Time Attack (the hotlap challenge) is suspected to need. AC's Time Attack
//! crashes in `evaluateTimeFromTrackSpline` on exports without them while Practice
//! and Race work; Mugello has them. `data/ideal_line.ai` is not one: AC builds the
//! ideal line from the AI line when it is missing (its log says "IDEAL LINE FROM AI
//! LINE"). Unconfirmed until an AC drive, so findings are warnings.

use crate::check::{Check, Finding};
use crate::track::{OVERLAYS_INI, PIT_LANE, TrackFolder};

/// Suspected prerequisites, each with why it is suspected.
pub const SUSPECTS: [(&str, &str); 2] = [
    (PIT_LANE, "the AI pit lane; Time Attack may need it"),
    (
        OVERLAYS_INI,
        "the Time Attack checkpoints; the prime suspect for its crash",
    ),
];

/// Warns about missing Time Attack prerequisites.
pub struct TimeAttack;

impl Check for TimeAttack {
    fn id(&self) -> &'static str {
        "time-attack"
    }

    fn description(&self) -> &'static str {
        "files Time Attack is suspected to need (pit_lane.ai, overlays.ini) are present"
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
    fn the_oval_has_checkpoints_but_no_pit_lane() {
        // Every export writes the checkpoints; the oval has no pit lane AI line.
        let found = Fixture::oval("oval").run(&TimeAttack);
        assert_eq!(found.len(), 1);
        assert!(found[0].starts_with("warning: ai/pit_lane.ai: missing"));
    }

    #[test]
    fn missing_checkpoints_are_named() {
        // Without overlays.ini the warning names it as the crash suspect.
        let fx = Fixture::oval("oval");
        fx.remove(OVERLAYS_INI);
        let found = fx.run(&TimeAttack);
        assert_eq!(found.len(), 2);
        assert!(found[1].starts_with("warning: data/overlays.ini: missing"));
    }

    #[test]
    fn present_files_pass() {
        // Presence is all this check looks at.
        let fx = Fixture::oval("oval");
        fx.write(PIT_LANE, b"x");
        fx.write(OVERLAYS_INI, b"x");
        assert!(fx.run(&TimeAttack).is_empty());
    }
}
