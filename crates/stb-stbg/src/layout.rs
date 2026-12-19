//! The package folder's layout (STBG-FR-7, STBG-FR-10): which folders and file types may be
//! in a `.stbg`, and that no Godot resource file is, anywhere.

use std::path::Path;

use crate::MANIFEST_FILE;
use crate::finding::Finding;

/// Each content folder and the file extensions it may hold.
pub const CONTENT_DIRS: [(&str, &[&str]); 6] = [
    ("meshes", &["glb"]),
    ("textures", &["png", "exr"]),
    ("maps", &["png", "exr"]),
    ("instances", &["bin"]),
    ("impostors", &["png"]),
    ("physics", &["bin"]),
];

/// Extensions of Godot resource and script files, never allowed in a package.
pub const GODOT_EXTENSIONS: [&str; 9] = [
    "tscn", "scn", "tres", "res", "import", "gdshader", "shader", "gd", "uid",
];

/// Godot project names, never allowed in a package.
pub const GODOT_NAMES: [&str; 2] = ["project.godot", ".godot"];

/// How deep the scan looks for stray files before giving up on a folder.
const MAX_DEPTH: usize = 8;

/// What a scan found: the content files (package-relative, `/`-separated) and any problems.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Layout {
    /// Every allowed file except the manifest.
    pub files: Vec<String>,
    /// Entries that break the layout rules.
    pub findings: Vec<Finding>,
}

/// Judges one entry by its package-relative path; `None` when it is allowed.
#[must_use]
pub fn classify(path: &str, is_dir: bool) -> Option<Finding> {
    // Godot files first, so their message is the specific one; then the folder rules.
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts.last().copied().unwrap_or_default();
    let extension = name.rsplit_once('.').map_or("", |(_, ext)| ext);
    if GODOT_NAMES.contains(&name) || (!is_dir && GODOT_EXTENSIONS.contains(&extension)) {
        return Some(Finding::error(
            path,
            "Godot resource files are not allowed in a .stbg (STBG-FR-10)",
        ));
    }
    match parts.as_slice() {
        [file] if *file == MANIFEST_FILE && !is_dir => None,
        [dir] if is_dir && allowed_extensions(dir).is_some() => None,
        [dir, file] => classify_content(path, dir, file, extension, is_dir),
        _ => Some(Finding::error(
            path,
            "not part of the .stbg layout (FORMAT.md, Folder layout)",
        )),
    }
}

/// Judges a file inside a content folder (or a folder that is not allowed there).
fn classify_content(
    path: &str,
    dir: &str,
    file: &str,
    extension: &str,
    is_dir: bool,
) -> Option<Finding> {
    // Content folders hold files directly, with an allowed extension and a portable name.
    let allowed = allowed_extensions(dir)?;
    if is_dir {
        return Some(Finding::error(path, "content folders hold no subfolders"));
    }
    if !allowed.contains(&extension) {
        return Some(Finding::error(
            path,
            format!("{dir}/ holds only {}", allowed.join(", ")),
        ));
    }
    let portable = file
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b));
    (!portable).then(|| Finding::error(path, "file names use only a-z, 0-9, '_', '.' and '-'"))
}

/// The extensions a content folder allows, or `None` if it is not one.
#[must_use]
pub fn allowed_extensions(dir: &str) -> Option<&'static [&'static str]> {
    // Look the folder up in the fixed table.
    CONTENT_DIRS
        .iter()
        .find(|(name, _)| *name == dir)
        .map(|(_, exts)| *exts)
}

/// Walks a package folder and judges every entry. A folder that cannot be listed is a
/// finding, not a failure, so one bad entry does not hide the rest.
#[must_use]
pub fn scan(root: &Path) -> Layout {
    // Depth-first walk from the root with package-relative names.
    let mut layout = Layout::default();
    walk(root, "", 0, &mut layout);
    layout.files.sort();
    layout
}

/// Judges the entries of one folder and walks into its subfolders.
fn walk(dir: &Path, prefix: &str, depth: usize, layout: &mut Layout) {
    // An unreadable folder is reported under its package path ("." for the root).
    let at = if prefix.is_empty() { "." } else { prefix };
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            return layout
                .findings
                .push(Finding::error(at, format!("cannot be listed: {e}")));
        }
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        // Links are refused (they could point outside the package); others are classified.
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            layout
                .findings
                .push(Finding::error(&path, "links are not allowed in a .stbg"));
            continue;
        }
        match classify(&path, kind.is_dir()) {
            Some(finding) => layout.findings.push(finding),
            None if !kind.is_dir() && path != MANIFEST_FILE => layout.files.push(path.clone()),
            None => {}
        }
        if kind.is_dir() && depth < MAX_DEPTH {
            walk(&entry.path(), &path, depth + 1, layout);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_allows_the_documented_layout() {
        assert_eq!(classify("manifest.json", false), None);
        for dir in ["meshes", "textures", "maps", "instances", "impostors"] {
            assert_eq!(classify(dir, true), None, "{dir}");
        }
        for file in [
            "meshes/road_x0_z0.glb",
            "textures/a.png",
            "maps/h.exr",
            "instances/pine.bin",
            "impostors/p.png",
        ] {
            assert_eq!(classify(file, false), None, "{file}");
        }
    }

    #[test]
    fn classify_refuses_godot_files_anywhere_with_the_rule_named() {
        for path in [
            "scene.tscn",
            "meshes/road.import",
            "textures/x.res",
            "project.godot",
            ".godot",
            "a/b/c.gdshader",
        ] {
            let finding = classify(path, path == ".godot").expect("refused");
            assert!(finding.message.contains("STBG-FR-10"), "{path}");
        }
    }

    #[test]
    fn classify_content_refuses_wrong_types_names_and_subfolders() {
        assert!(
            classify("meshes/road.obj", false)
                .expect("type")
                .message
                .contains("glb")
        );
        assert!(
            classify("textures/Road.png", false)
                .expect("name")
                .message
                .contains("a-z")
        );
        assert!(
            classify("maps/sub", true)
                .expect("folder")
                .message
                .contains("subfolders")
        );
        assert!(
            classify("notes.txt", false)
                .expect("stray")
                .message
                .contains("layout")
        );
        assert!(classify("manifest.json", true).is_some());
        assert!(classify("meshes/a/b.glb", false).is_some());
        assert_eq!(
            classify_content("x/a.png", "x", "a.png", "png", false),
            None
        );
    }

    #[test]
    fn allowed_extensions_looks_up_content_folders() {
        assert_eq!(allowed_extensions("maps"), Some(&["png", "exr"][..]));
        assert_eq!(allowed_extensions("scripts"), None);
    }

    #[test]
    fn scan_and_walk_list_files_and_find_stray_entries() {
        let dir = tempfile::tempdir().expect("temp dir");
        let root = dir.path();
        std::fs::write(root.join("manifest.json"), "{}").expect("write");
        std::fs::create_dir_all(root.join("meshes")).expect("mkdir");
        std::fs::create_dir_all(root.join("maps/deep")).expect("mkdir");
        std::fs::write(root.join("meshes/b.glb"), "").expect("write");
        std::fs::write(root.join("meshes/a.glb"), "").expect("write");
        std::fs::write(root.join("maps/deep/x.tres"), "").expect("write");
        let layout = scan(root);
        assert_eq!(layout.files, vec!["meshes/a.glb", "meshes/b.glb"]);
        let at: Vec<&str> = layout.findings.iter().map(|f| f.at.as_str()).collect();
        assert!(
            at.contains(&"maps/deep") && at.contains(&"maps/deep/x.tres"),
            "{at:?}"
        );
        let mut direct = Layout::default();
        walk(&root.join("meshes"), "meshes", 1, &mut direct);
        assert_eq!(direct.files.len(), 2);
        assert_eq!(scan(&root.join("missing")).findings[0].at, ".");
    }

    #[cfg(unix)]
    #[test]
    fn walk_refuses_links() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::os::unix::fs::symlink("/tmp", dir.path().join("maps")).expect("link");
        let layout = scan(dir.path());
        assert!(layout.findings[0].message.contains("links"));
    }
}
