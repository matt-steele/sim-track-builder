//! The result of validating one track: each check's findings and the overall verdict.

use std::fmt::{self, Write};

use crate::check::{Finding, Severity};

/// How a check, or a whole track, came out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    /// No findings.
    Pass,
    /// Only warnings.
    Warn,
    /// At least one error.
    Fail,
}

impl Status {
    /// The status a list of findings earns: its worst severity.
    #[must_use]
    pub fn of(findings: &[Finding]) -> Self {
        match findings.iter().map(|f| f.severity).max() {
            None => Self::Pass,
            Some(Severity::Warning) => Self::Warn,
            Some(Severity::Error) => Self::Fail,
        }
    }

    /// Upper-case label for reports.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

impl fmt::Display for Status {
    /// The [`Status::label`].
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// One check's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckResult {
    /// The check's id.
    pub id: &'static str,
    /// What the check verifies.
    pub description: &'static str,
    /// Everything it found.
    pub findings: Vec<Finding>,
}

impl CheckResult {
    /// This check's status.
    #[must_use]
    pub fn status(&self) -> Status {
        Status::of(&self.findings)
    }
}

/// Every check's outcome for one track folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// The track id (folder name).
    pub track: String,
    /// Results in the order the checks ran.
    pub results: Vec<CheckResult>,
}

impl Report {
    /// The worst status of any check.
    #[must_use]
    pub fn status(&self) -> Status {
        self.results
            .iter()
            .map(CheckResult::status)
            .max()
            .unwrap_or(Status::Pass)
    }

    /// Whether the track passes: no errors, and no warnings either when `strict`.
    #[must_use]
    pub fn passes(&self, strict: bool) -> bool {
        match self.status() {
            Status::Pass => true,
            Status::Warn => !strict,
            Status::Fail => false,
        }
    }

    /// How many findings have `severity`.
    #[must_use]
    pub fn count(&self, severity: Severity) -> usize {
        self.findings().filter(|f| f.severity == severity).count()
    }

    /// Every finding of every check, in order.
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.results.iter().flat_map(|r| r.findings.iter())
    }

    /// A plain-text report: one line per check, its findings indented beneath.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        // Writing to a String cannot fail.
        let _ = writeln!(out, "{}: {}", self.track, self.status());
        for result in &self.results {
            let _ = writeln!(
                out,
                "  [{}] {}: {}",
                result.status(),
                result.id,
                result.description
            );
            for finding in &result.findings {
                let _ = writeln!(out, "      {finding}");
            }
        }
        let _ = writeln!(
            out,
            "  {} error(s), {} warning(s)",
            self.count(Severity::Error),
            self.count(Severity::Warning)
        );
        out
    }
}

#[cfg(test)]
mod tests;
