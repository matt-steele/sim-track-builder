//! A problem found in a package: how bad it is, which field or file, and why.

use std::fmt;

/// How bad a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Worth knowing; the package still passes.
    Warning,
    /// The package fails.
    Error,
}

/// One finding.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// How bad it is.
    pub severity: Severity,
    /// The manifest field (`meshes[road].chunk`) or package path (`meshes/road.glb`).
    pub at: String,
    /// What is wrong, in plain words.
    pub message: String,
}

impl Finding {
    /// An error at `at`.
    pub fn error(at: impl Into<String>, message: impl Into<String>) -> Self {
        // Errors fail the package.
        Self {
            severity: Severity::Error,
            at: at.into(),
            message: message.into(),
        }
    }

    /// A warning at `at`.
    pub fn warning(at: impl Into<String>, message: impl Into<String>) -> Self {
        // Warnings are reported but pass.
        Self {
            severity: Severity::Warning,
            at: at.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Finding {
    /// Writes `error: <at>: <message>` (or `warning:`), the line format stb-plus uses.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.severity {
            Severity::Warning => "warning",
            Severity::Error => "error",
        };
        write!(f, "{label}: {}: {}", self.at, self.message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_and_warning_set_the_severity_and_display_labels_it() {
        let error = Finding::error("meshes[road].chunk", "no such chunk");
        assert_eq!(error.severity, Severity::Error);
        assert_eq!(
            error.to_string(),
            "error: meshes[road].chunk: no such chunk"
        );
        let warning = Finding::warning("textures/x.png", "not named by the manifest");
        assert_eq!(warning.severity, Severity::Warning);
        assert!(warning.to_string().starts_with("warning: textures/x.png"));
    }
}
