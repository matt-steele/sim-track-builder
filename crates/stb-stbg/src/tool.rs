//! The packaging run shared by the headless Godot tool and the `stbg-pack` command
//! (STBG-22): read the handoff, write and check the package, then have the engine load every
//! mesh and image it holds. Progress and exit codes follow the kn5 package (TP-143): lines in
//! a progress file the editor polls, and 0 passed, 1 failed, 2 could not run.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::cli::{EXIT_ERROR, EXIT_FAILED, EXIT_OK};
use crate::finding::{Finding, Severity};
use crate::layout::CONTENT_DIRS;
use crate::pack_io::write_package;
use crate::progress::ProgressFile;

/// How many steps a run announces.
const STEPS: usize = 3;
/// Folders whose files an engine can load (the others hold raw data).
const LOADABLE: [&str; 4] = ["meshes", "textures", "maps", "impostors"];

/// Loads a file the way the runtime will, so a package the engine cannot read fails here.
pub trait AssetLoader {
    /// Loads `path` (a `.glb` or an image) and says why not when it fails.
    ///
    /// # Errors
    /// The engine's reason the file cannot be loaded.
    fn load(&self, path: &Path) -> Result<(), String>;
}

/// A loader that accepts everything: the `stbg-pack` command has no engine to ask.
#[derive(Debug, Default, Clone, Copy)]
pub struct NoEngine;

impl AssetLoader for NoEngine {
    /// Accepts the file without opening it.
    fn load(&self, _path: &Path) -> Result<(), String> {
        Ok(())
    }
}

/// Turns a loader's answer into a result: an engine-side loader reports success as empty text
/// and failure as the reason, because that is the one shape a script callback can return.
///
/// # Errors
/// The reason, when `answer` is not blank.
pub fn answer_to_result(answer: &str) -> Result<(), String> {
    // Blank means loaded; anything else is the engine's complaint.
    if answer.trim().is_empty() {
        Ok(())
    } else {
        Err(answer.trim().to_string())
    }
}

/// Where a run's report goes: `<package>.report.json` beside the package folder.
#[must_use]
pub fn report_path(package: &Path) -> PathBuf {
    // Append to the whole name so `x.stbg` gives `x.stbg.report.json`.
    let mut name: OsString = package.as_os_str().to_owned();
    name.push(".report.json");
    PathBuf::from(name)
}

/// Runs the whole job and returns the exit code; `progress` is the file the editor polls.
pub fn run(handoff: &Path, out: &Path, progress: Option<&Path>, loader: &dyn AssetLoader) -> u8 {
    // A progress file that cannot be made is not worth stopping for; the exit code still says.
    let progress = progress.and_then(|p| ProgressFile::create(p).ok());
    let (code, text) = match job(handoff, out, progress.as_ref(), loader) {
        Ok(findings) => verdict(out, &findings),
        Err(why) => (EXIT_ERROR, Err(why)),
    };
    if let Some(file) = &progress {
        // Best effort: nothing more can be done when the progress file itself fails.
        let _ = match &text {
            Ok(report) => file.done(report),
            Err(why) => file.failed(why),
        };
    }
    code
}

/// Writes the report and picks the code: errors fail the run, warnings do not.
fn verdict(out: &Path, findings: &[Finding]) -> (u8, Result<String, String>) {
    let errors = findings
        .iter()
        .filter(|f| f.severity == Severity::Error)
        .count();
    let report = report_path(out);
    let body = json!({
        "package": out.file_name().map(|n| n.to_string_lossy()),
        "errors": errors,
        "warnings": findings.len() - errors,
        "findings": findings.iter().map(ToString::to_string).collect::<Vec<_>>(),
    });
    if let Err(why) = fs::write(&report, body.to_string() + "\n") {
        return (EXIT_ERROR, Err(format!("{}: {why}", report.display())));
    }
    let name = report
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    if errors == 0 {
        (EXIT_OK, Ok(name))
    } else {
        (EXIT_FAILED, Err(format!("{errors} errors, see {name}")))
    }
}

/// Tells the progress file step `n` is starting; a write that fails is not worth stopping for.
fn announce(progress: Option<&ProgressFile>, n: usize, label: &str) {
    if let Some(file) = progress {
        let _ = file.step(n, STEPS, label);
    }
}

/// The three steps; returns every finding, or why the run could not happen at all.
fn job(
    handoff: &Path,
    out: &Path,
    progress: Option<&ProgressFile>,
    loader: &dyn AssetLoader,
) -> Result<Vec<Finding>, String> {
    announce(progress, 1, "Pack the handoff");
    let report = write_package(handoff, out)?;
    announce(progress, 2, "Check the package");
    let mut findings = report.findings;
    announce(progress, 3, "Load every mesh and image");
    findings.extend(load_all(out, loader));
    Ok(findings)
}

/// Asks the engine to load each loadable file in the package; one finding per failure.
fn load_all(out: &Path, loader: &dyn AssetLoader) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (folder, _) in CONTENT_DIRS.iter().filter(|(f, _)| LOADABLE.contains(f)) {
        let Ok(entries) = fs::read_dir(out.join(folder)) else {
            continue;
        };
        let mut names: Vec<_> = entries.flatten().map(|e| e.file_name()).collect();
        names.sort();
        for name in names {
            let path = out.join(folder).join(&name);
            if let Err(why) = loader.load(&path) {
                findings.push(Finding::error(
                    format!("{folder}/{}", name.to_string_lossy()),
                    why,
                ));
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::write_example_handoff;

    /// Refuses every `.glb`, as an engine would a broken one.
    struct RefuseMeshes;

    impl AssetLoader for RefuseMeshes {
        fn load(&self, path: &Path) -> Result<(), String> {
            if path.extension().is_some_and(|e| e == "glb") {
                Err("engine could not parse it".into())
            } else {
                Ok(())
            }
        }
    }

    #[test]
    fn run_passes_a_good_handoff_and_writes_progress_and_report() {
        let handoff = write_example_handoff(2);
        let work = tempfile::tempdir().expect("temp dir");
        let out = work.path().join("track.stbg");
        let progress = work.path().join("progress.txt");
        assert_eq!(
            run(handoff.path(), &out, Some(&progress), &NoEngine),
            EXIT_OK
        );
        let lines = fs::read_to_string(&progress).expect("reads");
        assert_eq!(
            lines,
            "STEP 1/3 Pack the handoff\nSTEP 2/3 Check the package\nSTEP 3/3 Load every mesh and image\nDONE track.stbg.report.json\n"
        );
        assert!(report_path(&out).is_file());
    }

    #[test]
    fn run_fails_with_code_1_when_the_engine_cannot_load_a_file() {
        let handoff = write_example_handoff(1);
        let work = tempfile::tempdir().expect("temp dir");
        let out = work.path().join("track.stbg");
        let progress = work.path().join("progress.txt");
        assert_eq!(
            run(handoff.path(), &out, Some(&progress), &RefuseMeshes),
            EXIT_FAILED
        );
        let lines = fs::read_to_string(&progress).expect("reads");
        assert!(
            lines.ends_with("FAILED 2 errors, see track.stbg.report.json\n"),
            "{lines}"
        );
        let report = fs::read_to_string(report_path(&out)).expect("reads");
        assert!(report.contains("meshes/road_x0_z0.glb"));
    }

    #[test]
    fn run_exits_2_when_the_handoff_cannot_be_read_or_the_output_is_taken() {
        let work = tempfile::tempdir().expect("temp dir");
        let out = work.path().join("track.stbg");
        let progress = work.path().join("progress.txt");
        assert_eq!(
            run(&work.path().join("none"), &out, Some(&progress), &NoEngine),
            EXIT_ERROR
        );
        assert!(
            fs::read_to_string(&progress)
                .expect("reads")
                .starts_with("STEP 1/3")
        );
        let handoff = write_example_handoff(1);
        fs::create_dir_all(&out).expect("mkdir");
        fs::write(out.join("old.txt"), "x").expect("write");
        assert_eq!(run(handoff.path(), &out, None, &NoEngine), EXIT_ERROR);
    }

    #[test]
    fn answer_to_result_treats_blank_text_as_success() {
        assert_eq!(answer_to_result(""), Ok(()));
        assert_eq!(answer_to_result("  \n"), Ok(()));
        assert_eq!(answer_to_result(" bad mesh "), Err("bad mesh".to_string()));
    }

    #[test]
    fn report_path_appends_to_the_whole_name() {
        assert_eq!(
            report_path(Path::new("a/x.stbg")),
            Path::new("a/x.stbg.report.json")
        );
    }
}
