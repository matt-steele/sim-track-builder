//! Reads a handoff folder and writes the `.stbg` package folder (STBG-22). The decisions are
//! in [`crate::pack`]; this module only moves files, then runs the checker on the result so a
//! package that would not load is never reported as written.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::MANIFEST_FILE;
use crate::handoff::{
    HANDOFF_FILE, Handoff, MAX_HANDOFF_BYTES, WorldTransform, decode_world_transforms,
};
use crate::layout::CONTENT_DIRS;
use crate::pack::plan;
use crate::package::{Report, check_package};

/// The handoff folder that holds the world-space instance transforms.
pub const PLACEMENTS_DIR: &str = "placements";
/// The content folder the packager writes itself (instance buffers), never copies.
const GENERATED_DIR: &str = "instances";

/// A handoff folder read into memory (everything but the files it only copies).
#[derive(Debug)]
pub struct HandoffFolder {
    /// The parsed document.
    pub handoff: Handoff,
    /// World transforms of each instance set, by set id.
    pub placements: BTreeMap<String, Vec<WorldTransform>>,
}

/// Reads `handoff.json` and every placements file it names.
///
/// # Errors
/// When the folder or document cannot be read or parsed, or a placements file is missing,
/// outside `placements/` or damaged. The message names the file or field.
pub fn read_handoff(dir: &Path) -> Result<HandoffFolder, String> {
    // The document first; its size is capped before it is read.
    let doc = dir.join(HANDOFF_FILE);
    let meta = fs::metadata(&doc).map_err(|e| format!("{HANDOFF_FILE}: {e}"))?;
    if meta.len() > MAX_HANDOFF_BYTES {
        return Err(format!(
            "{HANDOFF_FILE} is larger than {MAX_HANDOFF_BYTES} bytes"
        ));
    }
    let text = fs::read_to_string(&doc).map_err(|e| format!("{HANDOFF_FILE}: {e}"))?;
    let handoff = Handoff::parse(&text).map_err(|e| format!("{HANDOFF_FILE}: {e}"))?;
    // Then each set's world transforms.
    let mut placements = BTreeMap::new();
    for set in &handoff.instances {
        let relative =
            placements_path(&set.file).map_err(|e| format!("instances[{}].file {e}", set.id))?;
        let bytes = fs::read(dir.join(&relative)).map_err(|e| format!("{}: {e}", set.file))?;
        let transforms =
            decode_world_transforms(&bytes, set.count).map_err(|e| format!("{} {e}", set.file))?;
        placements.insert(set.id.clone(), transforms);
    }
    Ok(HandoffFolder {
        handoff,
        placements,
    })
}

/// Checks that `file` is `placements/<name>.bin` with a plain name and returns it.
fn placements_path(file: &str) -> Result<String, String> {
    // One folder deep, a plain name, the right extension: nothing that could leave the folder.
    let name = file
        .strip_prefix(PLACEMENTS_DIR)
        .and_then(|rest| rest.strip_prefix('/'))
        .filter(|n| n.strip_suffix(".bin").is_some_and(|stem| !stem.is_empty()))
        .filter(|n| !n.starts_with('.'))
        .filter(|n| {
            n.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b))
        });
    name.map(|_| file.to_string()).ok_or_else(|| {
        format!("`{file}` must be {PLACEMENTS_DIR}/<name>.bin with a-z, 0-9, _, . and - only")
    })
}

/// Copies the regular files of `from/<folder>` into `to/<folder>`; a missing folder is fine.
fn copy_folder(from: &Path, to: &Path, folder: &str) -> Result<(), String> {
    let source = from.join(folder);
    let Ok(entries) = fs::read_dir(&source) else {
        return Ok(());
    };
    fs::create_dir_all(to.join(folder)).map_err(|e| format!("{folder}: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{folder}: {e}"))?;
        let path = entry.path();
        // Links and subfolders are not handoff files; refuse rather than follow them.
        let kind = entry
            .file_type()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if !kind.is_file() {
            return Err(format!(
                "{}: only plain files are allowed here",
                path.display()
            ));
        }
        fs::copy(&path, to.join(folder).join(entry.file_name()))
            .map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

/// Writes the package for the handoff at `handoff_dir` into the new folder `out`, then checks it.
///
/// # Errors
/// When the handoff cannot be read or planned, `out` already holds files, or a file cannot be
/// copied or written. The checker's findings come back in the report, not as an error.
pub fn write_package(handoff_dir: &Path, out: &Path) -> Result<Report, String> {
    // Refuse to mix with an earlier package.
    if out.exists()
        && fs::read_dir(out)
            .map_err(|e| format!("{}: {e}", out.display()))?
            .next()
            .is_some()
    {
        return Err(format!("{} already holds files", out.display()));
    }
    let folder = read_handoff(handoff_dir)?;
    let plan = plan(&folder.handoff, &folder.placements)?;
    // Copy the files Blender wrote, then write the ones made here.
    fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    for (name, _) in CONTENT_DIRS.iter().filter(|(n, _)| *n != GENERATED_DIR) {
        copy_folder(handoff_dir, out, name)?;
    }
    for (path, bytes) in &plan.buffers {
        let disk = out.join(path);
        fs::create_dir_all(out.join(GENERATED_DIR)).map_err(|e| format!("{path}: {e}"))?;
        fs::write(&disk, bytes).map_err(|e| format!("{path}: {e}"))?;
    }
    fs::write(out.join(MANIFEST_FILE), plan.manifest.to_json())
        .map_err(|e| format!("{MANIFEST_FILE}: {e}"))?;
    check_package(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::write_example_handoff;

    #[test]
    fn write_package_copies_files_writes_buffers_and_returns_a_passing_report() {
        let handoff = write_example_handoff(3);
        let work = tempfile::tempdir().expect("temp dir");
        let out = work.path().join("t.stbg");
        let report = write_package(handoff.path(), &out).expect("writes");
        assert!(report.passed(), "{:?}", report.findings);
        for file in [
            "manifest.json",
            "meshes/road_x0_z0.glb",
            "instances/rock_x1_z0.bin",
            "physics/road_surface.bin",
        ] {
            assert!(out.join(file).is_file(), "{file}");
        }
        assert!(!out.join("placements").exists());
        // Writing again into the same folder is refused, not merged.
        assert!(
            write_package(handoff.path(), &out)
                .unwrap_err()
                .contains("already holds files")
        );
    }

    #[test]
    fn read_handoff_names_a_missing_document_file_or_damaged_placements() {
        let work = tempfile::tempdir().expect("temp dir");
        assert!(
            read_handoff(work.path())
                .unwrap_err()
                .contains("handoff.json")
        );
        let handoff = write_example_handoff(2);
        assert_eq!(
            read_handoff(handoff.path()).expect("reads").placements["rock"].len(),
            2
        );
        std::fs::write(handoff.path().join("placements/rock.bin"), b"junk").expect("write");
        assert!(
            read_handoff(handoff.path())
                .unwrap_err()
                .contains("placements/rock.bin")
        );
        std::fs::remove_file(handoff.path().join("placements/rock.bin")).expect("remove");
        assert!(
            read_handoff(handoff.path())
                .unwrap_err()
                .contains("placements/rock.bin")
        );
        std::fs::write(handoff.path().join("handoff.json"), "{").expect("write");
        assert!(
            read_handoff(handoff.path())
                .unwrap_err()
                .contains("handoff.json")
        );
    }

    #[test]
    fn placements_path_allows_only_plain_names_in_placements() {
        assert!(placements_path("placements/rock.bin").is_ok());
        for bad in [
            "rock.bin",
            "placements/",
            "placements/../x.bin",
            "/placements/a.bin",
            "placements/a/b.bin",
            "placements/A.bin",
            "placements/a.txt",
            "placements/.bin",
            "placements/a\\b.bin",
        ] {
            assert!(placements_path(bad).is_err(), "{bad}");
        }
        let handoff = write_example_handoff(1);
        let mut doc: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(handoff.path().join("handoff.json")).expect("reads"),
        )
        .expect("json");
        doc["instances"][0]["file"] = "../outside.bin".into();
        std::fs::write(handoff.path().join("handoff.json"), doc.to_string()).expect("write");
        assert!(
            read_handoff(handoff.path())
                .unwrap_err()
                .contains("instances[rock].file")
        );
    }

    #[test]
    fn copy_folder_skips_a_missing_folder_and_refuses_subfolders() {
        let from = tempfile::tempdir().expect("temp dir");
        let to = tempfile::tempdir().expect("temp dir");
        assert!(copy_folder(from.path(), to.path(), "textures").is_ok());
        assert!(!to.path().join("textures").exists());
        std::fs::create_dir_all(from.path().join("textures/sub")).expect("mkdir");
        assert!(
            copy_folder(from.path(), to.path(), "textures")
                .unwrap_err()
                .contains("plain files")
        );
    }
}
