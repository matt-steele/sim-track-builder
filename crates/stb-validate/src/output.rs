//! Report formats for CI: GitHub Actions annotations, which show on the PR's
//! changed-files view and the check's page, and a Markdown summary for the
//! job's summary page (`$GITHUB_STEP_SUMMARY`).

use std::fmt::Write;
use std::path::Path;

use crate::check::{Finding, Severity};
use crate::report::{Report, Status};

/// Annotation title prefix, so the validator's findings are easy to spot among others.
const TITLE_PREFIX: &str = "stb-validate";

/// Escapes a value for an annotation's message (GitHub's workflow command rules).
fn escape_data(text: &str) -> String {
    text.replace('%', "%25")
        .replace('\r', "%0D")
        .replace('\n', "%0A")
}

/// Escapes a value for an annotation property such as `file` or `title`.
fn escape_property(text: &str) -> String {
    escape_data(text).replace(':', "%3A").replace(',', "%2C")
}

/// The GitHub command level for a severity.
const fn level(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    }
}

/// `file` inside `folder` with `/` separators, as GitHub matches annotation paths on every OS.
fn annotation_path(folder: &Path, file: &str) -> String {
    let base = folder.to_string_lossy().replace('\\', "/");
    format!("{}/{file}", base.trim_end_matches('/'))
}

/// One `::error file=...,title=...::message` line per finding. `folder` is the
/// track folder as given on the command line, so file paths point into the repository.
#[must_use]
pub fn github_annotations(report: &Report, folder: &Path) -> String {
    let mut out = String::new();
    for result in &report.results {
        for finding in &result.findings {
            let title = format!("{TITLE_PREFIX} {}: {}", report.track, result.id);
            let file = finding
                .file
                .as_ref()
                .map(|f| format!("file={},", escape_property(&annotation_path(folder, f))))
                .unwrap_or_default();
            // Writing to a String cannot fail.
            let _ = writeln!(
                out,
                "::{} {file}title={}::{}",
                level(finding.severity),
                escape_property(&title),
                escape_data(&finding.message)
            );
        }
    }
    out
}

/// A badge for a status, readable without colour.
const fn badge(status: Status) -> &'static str {
    match status {
        Status::Pass => "✅ PASS",
        Status::Warn => "⚠️ WARN",
        Status::Fail => "❌ FAIL",
    }
}

/// Makes text safe inside a Markdown table cell or list item.
fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace(['\r', '\n'], " ")
}

/// One finding as a Markdown list item.
fn item(finding: &Finding) -> String {
    let file = finding
        .file
        .as_deref()
        .map(|f| format!("`{}` ", cell(f)))
        .unwrap_or_default();
    format!(
        "- **{}** {file}{}",
        finding.severity,
        cell(&finding.message)
    )
}

/// A Markdown section for one track: a table of checks, then every finding.
#[must_use]
pub fn markdown_summary(report: &Report) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "### `{}`: {}\n",
        cell(&report.track),
        badge(report.status())
    );
    let _ = writeln!(
        out,
        "| Check | Result | What it verifies |\n| --- | --- | --- |"
    );
    for r in &report.results {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} |",
            r.id,
            badge(r.status()),
            cell(&r.description)
        );
    }
    let findings: Vec<String> = report.findings().map(item).collect();
    if !findings.is_empty() {
        let _ = writeln!(out, "\n{}", findings.join("\n"));
    }
    out.push('\n');
    out
}

#[cfg(test)]
mod tests;
