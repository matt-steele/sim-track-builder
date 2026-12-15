//! The interface every validation check implements, and what a check reports.
//!
//! A check is anything that can look at a [`TrackFolder`] and list problems. The
//! built-in checks live in [`crate::checks`]; other loaders (such as Formula
//! Libre's headless AC1 loader) plug in by implementing [`Check`] and being
//! added to a [`crate::Validator`].

use std::fmt;

use crate::track::TrackFolder;

/// How serious a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Worth knowing, but the track should still load and drive.
    Warning,
    /// AC or Formula Libre will refuse the track, crash, or misbehave.
    Error,
}

impl fmt::Display for Severity {
    /// Lower-case name, as used in reports and CI annotations.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // One word per level.
        f.write_str(match self {
            Self::Warning => "warning",
            Self::Error => "error",
        })
    }
}

/// One problem a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// How serious it is.
    pub severity: Severity,
    /// The file it is about, relative to the track folder with `/` separators, if any.
    pub file: Option<String>,
    /// One-line description of the problem.
    pub message: String,
}

impl Finding {
    /// An error about `file` (relative path).
    #[must_use]
    pub fn error(file: &str, message: impl Into<String>) -> Self {
        Self::new(Severity::Error, Some(file), message)
    }

    /// A warning about `file` (relative path).
    #[must_use]
    pub fn warning(file: &str, message: impl Into<String>) -> Self {
        Self::new(Severity::Warning, Some(file), message)
    }

    /// A finding at `severity`, about `file` if given.
    #[must_use]
    ///
    /// Control characters (such as a newline inside a mesh name read from a file) become
    /// spaces, so a finding is always one line and can never inject a CI workflow command.
    pub fn new(severity: Severity, file: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            severity,
            file: file.map(one_line),
            message: one_line(&message.into()),
        }
    }
}

/// `text` with every control character replaced by a space.
fn one_line(text: &str) -> String {
    text.replace(char::is_control, " ")
}

impl fmt::Display for Finding {
    /// `error: file: message`, or `error: message` with no file.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The file is optional, so it is only printed when known.
        match &self.file {
            Some(file) => write!(f, "{}: {file}: {}", self.severity, self.message),
            None => write!(f, "{}: {}", self.severity, self.message),
        }
    }
}

/// A validation check. Implement this to add a check, such as another sim's loader.
///
/// Checks must not panic on bad input: every malformed file becomes a [`Finding`].
/// A check that depends on a file another check owns (for example the markers
/// check needs the `.kn5`) skips quietly when that file cannot be read, because
/// the owning check already reports it.
pub trait Check {
    /// Short stable id in kebab case, such as `kn5-read`. Used in reports and to select checks.
    fn id(&self) -> &str;

    /// One-line description of what the check verifies, for reports.
    fn description(&self) -> &str;

    /// Looks at the track and returns every problem found (empty when it passes).
    fn run(&self, track: &TrackFolder) -> Vec<Finding>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_outrank_warnings() {
        // Ordering lets a report pick the worst finding with max().
        assert!(Severity::Error > Severity::Warning);
        assert_eq!(Severity::Error.to_string(), "error");
        assert_eq!(Severity::Warning.to_string(), "warning");
    }

    #[test]
    fn findings_carry_severity_file_and_message() {
        // The helpers set the severity; display includes the file only when there is one.
        let e = Finding::error("a.kn5", "broken");
        assert_eq!(e.severity, Severity::Error);
        assert_eq!(e.to_string(), "error: a.kn5: broken");
        let w = Finding::warning("b.ini", "odd");
        assert_eq!(w.severity, Severity::Warning);
        assert_eq!(w.file.as_deref(), Some("b.ini"));
        let bare = Finding::new(Severity::Warning, None, "general");
        // A newline from file content cannot start a new output line.
        let crafted = Finding::new(Severity::Error, Some("a\nb"), "mesh x\n::error::injected");
        assert_eq!(crafted.to_string(), "error: a b: mesh x ::error::injected");
        assert_eq!(bare.to_string(), "warning: general");
    }
}
