//! Checks a whole package folder: layout, manifest parse, then the manifest rules.

use std::path::Path;

use crate::MANIFEST_FILE;
use crate::check::{check_manifest, referenced_paths};
use crate::files::DirFiles;
use crate::finding::{Finding, Severity};
use crate::layout;
use crate::manifest::Manifest;

/// The largest manifest the checker reads, so a hostile file cannot exhaust memory.
pub const MAX_MANIFEST_BYTES: u64 = 256 * 1024 * 1024;

/// What a check found.
#[derive(Debug, Clone, Default)]
pub struct Report {
    /// The manifest, when it parsed.
    pub manifest: Option<Manifest>,
    /// Every problem, errors and warnings.
    pub findings: Vec<Finding>,
}

impl Report {
    /// Whether the package passes: no errors (warnings allowed).
    #[must_use]
    pub fn passed(&self) -> bool {
        !self.findings.iter().any(|f| f.severity == Severity::Error)
    }
}

/// Checks the package folder at `root`.
///
/// # Errors
/// When `root` is not a folder, or its manifest is missing, too large or not UTF-8: the
/// package cannot be read at all.
pub fn check_package(root: &Path) -> Result<Report, String> {
    // Read the manifest first; without it nothing else can be judged.
    let text = read_manifest(root)?;
    let scanned = layout::scan(root);
    let mut report = Report {
        manifest: None,
        findings: scanned.findings,
    };
    let manifest = match Manifest::parse(&text) {
        Ok(manifest) => manifest,
        Err(why) => {
            report.findings.push(Finding::error(MANIFEST_FILE, why));
            return Ok(report);
        }
    };
    // Rules, then files nobody names.
    report
        .findings
        .extend(check_manifest(&manifest, &DirFiles::new(root)));
    let named = referenced_paths(&manifest);
    for path in scanned.files.iter().filter(|p| !named.contains(*p)) {
        report
            .findings
            .push(Finding::warning(path, "not named by the manifest"));
    }
    report.manifest = Some(manifest);
    Ok(report)
}

/// Reads `manifest.json` from a package folder, refusing a missing or oversized one.
///
/// # Errors
/// When the folder or manifest is missing, the manifest is over [`MAX_MANIFEST_BYTES`], or it
/// is not UTF-8.
pub fn read_manifest(root: &Path) -> Result<String, String> {
    // Check it is a folder and the manifest's size before reading it whole.
    if !root.is_dir() {
        return Err(format!("{} is not a folder", root.display()));
    }
    let path = root.join(MANIFEST_FILE);
    let meta = std::fs::metadata(&path)
        .map_err(|_| format!("{} has no {MANIFEST_FILE}", root.display()))?;
    if meta.len() > MAX_MANIFEST_BYTES {
        return Err(format!(
            "{} is over {MAX_MANIFEST_BYTES} bytes",
            path.display()
        ));
    }
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{example_json, write_example_package as write_example};

    #[test]
    fn check_package_passes_the_example_and_warns_about_unnamed_files() {
        let dir = write_example();
        let report = check_package(dir.path()).expect("readable");
        assert!(
            report.passed() && report.findings.is_empty(),
            "{:?}",
            report.findings
        );
        assert!(report.manifest.is_some());
        std::fs::write(dir.path().join("textures/spare.png"), b"x").expect("write");
        let report = check_package(dir.path()).expect("readable");
        assert!(report.passed());
        assert_eq!(report.findings[0].at, "textures/spare.png");
    }

    #[test]
    fn check_package_reports_parse_layout_and_rule_errors() {
        let dir = write_example();
        std::fs::write(dir.path().join("track.tscn"), "").expect("write");
        let broken = example_json().replace("\"x0_z0\", \"origin\"", "\"x0_z0\", \"orign\"");
        std::fs::write(dir.path().join(MANIFEST_FILE), broken).expect("write");
        let report = check_package(dir.path()).expect("readable");
        assert!(!report.passed());
        let at: Vec<&str> = report.findings.iter().map(|f| f.at.as_str()).collect();
        assert_eq!(at, ["track.tscn", "manifest.json"]);
        assert!(report.findings[1].message.contains("orign"));
        assert!(report.manifest.is_none());
    }

    #[test]
    fn read_manifest_refuses_what_cannot_be_read() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(
            read_manifest(&dir.path().join("none"))
                .unwrap_err()
                .contains("not a folder")
        );
        assert!(
            read_manifest(dir.path())
                .unwrap_err()
                .contains("no manifest.json")
        );
        std::fs::write(dir.path().join(MANIFEST_FILE), [0xff, 0xfe]).expect("write");
        assert!(read_manifest(dir.path()).is_err());
        assert!(check_package(dir.path()).is_err());
    }
}
