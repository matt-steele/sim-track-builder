//! The rules a JSON Schema cannot express (docs/stbg/0.3.0/FORMAT.md): versions,
//! cross-references, files, chunk origins and bounds, the extent limit, lap distances and
//! binary headers. Each part returns findings; none stops at the first problem.

mod data;
mod lap;
mod refs;
mod road;
mod space;

pub use refs::referenced_paths;

use crate::files::PackageFiles;
use crate::finding::Finding;
use crate::manifest::Manifest;
use crate::version::{Version, check_readable, check_runtime};
use crate::{EXTENT_LIMIT_M, FORMAT_NAME, FORMAT_VERSION, READER_VERSION};

/// Checks a parsed manifest against the package's files.
#[must_use]
pub fn check_manifest(manifest: &Manifest, files: &dyn PackageFiles) -> Vec<Finding> {
    // Header first; if the version cannot be read the rest would be guesswork.
    let mut findings = check_header(manifest);
    if findings.iter().any(|f| f.at.ends_with("version")) {
        return findings;
    }
    findings.extend(refs::check(manifest, files));
    findings.extend(space::check(manifest));
    findings.extend(lap::check(manifest));
    findings.extend(data::check(manifest, files));
    findings.extend(road::check(manifest, files));
    findings
}

/// Checks the format name, versions and the fixed world values.
///
/// # Panics
/// Never: the version constants are valid semver (a unit test parses them).
#[must_use]
pub fn check_header(manifest: &Manifest) -> Vec<Finding> {
    // Each fixed value is compared with its constant; versions follow the README rule.
    let mut findings = Vec::new();
    if manifest.format != FORMAT_NAME {
        findings.push(Finding::error(
            "format",
            format!("must be \"{FORMAT_NAME}\""),
        ));
    }
    let supported = Version::parse(FORMAT_VERSION).expect("constant is valid");
    let reader = Version::parse(READER_VERSION).expect("constant is valid");
    match Version::parse(&manifest.format_version).and_then(|v| check_readable(v, supported)) {
        Ok(()) => {}
        Err(why) => findings.push(Finding::error("format_version", why)),
    }
    match Version::parse(&manifest.min_runtime_version).and_then(|v| check_runtime(v, reader)) {
        Ok(()) => {}
        Err(why) => findings.push(Finding::error("min_runtime_version", why)),
    }
    let world = &manifest.world;
    if world.units != "metres" {
        findings.push(Finding::error("world.units", "must be \"metres\""));
    }
    if world.up_axis != "+y" {
        findings.push(Finding::error("world.up_axis", "must be \"+y\""));
    }
    if world.extent_limit_m != EXTENT_LIMIT_M {
        findings.push(Finding::error(
            "world.extent_limit_m",
            format!("must be {EXTENT_LIMIT_M} in this version"),
        ));
    }
    if world.chunk_size_m <= 0.0 || world.max_local_height_m <= 0.0 {
        findings.push(Finding::error(
            "world",
            "chunk_size_m and max_local_height_m must be positive",
        ));
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{example, example_files};

    #[test]
    fn check_manifest_passes_the_example_with_its_files() {
        let findings = check_manifest(&example(), &example_files());
        assert!(findings.is_empty(), "{findings:?}");
    }

    #[test]
    fn check_manifest_stops_after_an_unreadable_version() {
        let mut manifest = example();
        manifest.format_version = "1.0.0".into();
        manifest.meshes[0].chunk = "x9_z9".into();
        let findings = check_manifest(&manifest, &example_files());
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].at, "format_version");
    }

    #[test]
    fn check_header_names_each_wrong_fixed_value() {
        let mut manifest = example();
        manifest.format = "kn5".into();
        manifest.format_version = "0.1".into();
        manifest.min_runtime_version = "0.9.0".into();
        manifest.world.units = "feet".into();
        manifest.world.up_axis = "+z".into();
        manifest.world.extent_limit_m = 50_000.0;
        manifest.world.chunk_size_m = 0.0;
        let at: Vec<String> = check_header(&manifest).into_iter().map(|f| f.at).collect();
        let expected = [
            "format",
            "format_version",
            "min_runtime_version",
            "world.units",
            "world.up_axis",
            "world.extent_limit_m",
            "world",
        ];
        assert_eq!(at, expected);
    }
}
