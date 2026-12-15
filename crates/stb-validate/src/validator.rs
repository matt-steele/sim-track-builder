//! The list of checks to run, and running them over a track folder.

use crate::check::Check;
use crate::checks;
use crate::report::{CheckResult, Report};
use crate::track::TrackFolder;

/// An ordered set of checks. Start from [`Validator::builtin`] and [`Validator::with`]
/// more, such as a check that drives Formula Libre's loader.
pub struct Validator {
    /// Checks in the order they run.
    checks: Vec<Box<dyn Check>>,
}

impl Validator {
    /// A validator with no checks.
    #[must_use]
    pub fn empty() -> Self {
        Self { checks: Vec::new() }
    }

    /// A validator with every built-in check, cheapest first.
    #[must_use]
    pub fn builtin() -> Self {
        checks::builtin()
            .into_iter()
            .fold(Self::empty(), Self::with)
    }

    /// Adds `check` to run after the others.
    #[must_use]
    pub fn with(mut self, check: Box<dyn Check>) -> Self {
        self.checks.push(check);
        self
    }

    /// Keeps only the checks whose ids are in `ids`, in their existing order.
    #[must_use]
    pub fn only(mut self, ids: &[&str]) -> Self {
        self.checks.retain(|c| ids.contains(&c.id()));
        self
    }

    /// The ids of the checks, in run order.
    #[must_use]
    pub fn ids(&self) -> Vec<&'static str> {
        self.checks.iter().map(|c| c.id()).collect()
    }

    /// Each check's id and description, in run order.
    #[must_use]
    pub fn descriptions(&self) -> Vec<(&'static str, &'static str)> {
        self.checks
            .iter()
            .map(|c| (c.id(), c.description()))
            .collect()
    }

    /// Runs every check over `track`.
    #[must_use]
    pub fn run(&self, track: &TrackFolder) -> Report {
        // Checks share the folder's cache, so each file is parsed once.
        let results = self
            .checks
            .iter()
            .map(|check| CheckResult {
                id: check.id(),
                description: check.description(),
                findings: check.run(track),
            })
            .collect();
        Report {
            track: track.id().to_owned(),
            results,
        }
    }
}

impl Default for Validator {
    /// The built-in checks.
    fn default() -> Self {
        Self::builtin()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::Finding;

    /// A check that always reports one warning, standing in for a plug-in.
    struct AlwaysWarns;

    impl Check for AlwaysWarns {
        fn id(&self) -> &'static str {
            "always-warns"
        }
        fn description(&self) -> &'static str {
            "test plug-in"
        }
        fn run(&self, track: &TrackFolder) -> Vec<Finding> {
            vec![Finding::warning(track.id(), "hello")]
        }
    }

    #[test]
    fn plug_ins_run_after_the_builtins() {
        // An extra check is appended and its findings appear under its id.
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("empty_track");
        std::fs::create_dir(&folder).unwrap();
        let track = TrackFolder::open(&folder).unwrap();
        let validator = Validator::default().with(Box::new(AlwaysWarns));
        assert_eq!(validator.ids().last(), Some(&"always-warns"));
        assert_eq!(validator.ids().len(), Validator::builtin().ids().len() + 1);
        assert_eq!(
            validator.descriptions().last(),
            Some(&("always-warns", "test plug-in"))
        );
        let report = validator.only(&["always-warns"]).run(&track);
        assert_eq!(report.track, "empty_track");
        assert_eq!(report.results.len(), 1);
        assert_eq!(report.results[0].description, "test plug-in");
        assert_eq!(report.results[0].findings[0].message, "hello");
    }

    #[test]
    fn empty_validator_passes_anything() {
        // No checks, no findings.
        let dir = tempfile::tempdir().unwrap();
        let track = TrackFolder::open(dir.path()).unwrap();
        assert!(Validator::empty().run(&track).results.is_empty());
    }
}
