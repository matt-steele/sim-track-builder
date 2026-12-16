//! Test fixtures: track folders on disk, built from scratch or exported by the core.

use std::path::PathBuf;

use stb_core::export::{ExportSpec, build_track_files, write_files};
use stb_core::kn5::{Kn5, Mesh, Vertex, read_kn5, write_kn5};
use stb_core::track::{CentrelineSource, OvalSpec};
use tempfile::TempDir;

use crate::check::{Check, Finding, Severity};
use crate::track::TrackFolder;

/// Texture side for exported fixtures, small so tests stay fast.
const FIXTURE_TEXTURE_SIDE: u32 = 16;
/// The CI's point-to-point hillclimb (T-071).
const HILLCLIMB: &str = include_str!("../tests/fixtures/hillclimb-point-to-point.stbtrack");
/// A track id the exporter accepts, for fixtures whose folder is renamed afterwards.
const VALID_FIXTURE_ID: &str = "oval";

/// A track folder in a temporary directory, deleted when dropped.
pub struct Fixture {
    /// Keeps the temporary directory alive.
    _dir: TempDir,
    /// The track folder inside it.
    pub root: PathBuf,
}

impl Fixture {
    /// An empty track folder named `id`.
    pub fn empty(id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join(id);
        std::fs::create_dir(&root).unwrap();
        Self { _dir: dir, root }
    }

    /// The default oval, exported by the core into a folder named `id`.
    pub fn oval(id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let line = OvalSpec::default().centreline().unwrap();
        let mut spec = ExportSpec::new(id);
        spec.texture_side = FIXTURE_TEXTURE_SIDE;
        let files = build_track_files(&line, &spec).unwrap();
        let root = write_files(dir.path(), &files).unwrap();
        Self { _dir: dir, root }
    }

    /// The default oval exported as `oval`, in a folder renamed to `folder`, which may
    /// break the id rule the exporter enforces (as a third-party track's folder might).
    pub fn oval_in_folder(folder: &str) -> Self {
        let Self { _dir: dir, root } = Self::oval(VALID_FIXTURE_ID);
        let renamed = root.with_file_name(folder);
        std::fs::rename(&root, &renamed).unwrap();
        Self {
            _dir: dir,
            root: renamed,
        }
    }

    /// The default oval raised onto `surface`, exported by the core into a folder named `id`.
    pub fn lifted_oval(id: &str, surface: &dyn stb_core::surface::RoadSurface) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let flat = OvalSpec::default().centreline().unwrap();
        let line = stb_core::surface::lift(&flat, surface).unwrap();
        let mut spec = ExportSpec::new(id);
        spec.texture_side = FIXTURE_TEXTURE_SIDE;
        let files = build_track_files(&line, &spec).unwrap();
        let root = write_files(dir.path(), &files).unwrap();
        Self { _dir: dir, root }
    }

    /// The point-to-point hillclimb fixture (T-071), exported by the editor into a folder
    /// named `id`.
    pub fn hillclimb(id: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut editor = stb_core::editor::Editor::default();
        let doc = stb_core::editor::open_file(HILLCLIMB).unwrap();
        editor.open(doc, 0).unwrap();
        let mut spec = ExportSpec::new(id);
        spec.texture_side = FIXTURE_TEXTURE_SIDE;
        let built = editor.build_export(&spec).unwrap();
        let root = write_files(dir.path(), &built.files).unwrap();
        Self { _dir: dir, root }
    }

    /// Writes `bytes` to `path` (relative), creating folders.
    pub fn write(&self, path: &str, bytes: impl AsRef<[u8]>) {
        let full = self.root.join(path);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, bytes).unwrap();
    }

    /// Reads `path` (relative).
    pub fn read(&self, path: &str) -> Vec<u8> {
        std::fs::read(self.root.join(path)).unwrap()
    }

    /// Deletes `path` (relative).
    pub fn remove(&self, path: &str) {
        std::fs::remove_file(self.root.join(path)).unwrap();
    }

    /// Reads `path` as a `.kn5`, lets `edit` change it, and writes it back.
    pub fn edit_kn5(&self, path: &str, edit: impl FnOnce(&mut Kn5)) {
        let mut kn5 = read_kn5(&self.read(path)).unwrap();
        edit(&mut kn5);
        self.write(path, write_kn5(&kn5).unwrap());
    }

    /// Opens the folder fresh, so nothing is cached from an earlier look.
    pub fn track(&self) -> TrackFolder {
        TrackFolder::open(&self.root).unwrap()
    }

    /// `check`'s findings on this folder, as `severity: file: message` lines.
    pub fn run(&self, check: &dyn Check) -> Vec<String> {
        check
            .run(&self.track())
            .iter()
            .map(Finding::to_string)
            .collect()
    }

    /// Only `check`'s errors.
    pub fn errors(&self, check: &dyn Check) -> Vec<String> {
        check
            .run(&self.track())
            .into_iter()
            .filter(|f| f.severity == Severity::Error)
            .map(|f| f.to_string())
            .collect()
    }
}

/// Whether any line contains `needle`.
pub fn mentions(lines: &[String], needle: &str) -> bool {
    lines.iter().any(|l| l.contains(needle))
}

/// A mesh with `count` default vertices, no triangles and material 0.
pub fn mesh(count: usize) -> Mesh {
    Mesh {
        cast_shadows: false,
        visible: true,
        transparent: false,
        vertices: vec![Vertex::default(); count],
        indices: Vec::new(),
        material: 0,
        layer: 0,
        lod_in: 0.0,
        lod_out: 0.0,
        bounds_center: [0.0; 3],
        bounds_radius: 0.0,
        renderable: true,
    }
}

/// An AI point at ground position (`x`, `z`), `distance` metres along, heading +X.
pub fn ai_point(x: f64, z: f64, distance: f32) -> stb_core::acdata::AiPoint {
    use stb_core::math::Vec3;
    stb_core::acdata::AiPoint {
        position: Vec3::new(x, 0.0, z),
        distance,
        speed: 10.0,
        gas: 0.0,
        brake: 0.0,
        lateral_g: 0.0,
        radius: 100.0,
        left: 5.0,
        right: 5.0,
        forward: Vec3::new(1.0, 0.0, 0.0),
    }
}

/// The node named `name` anywhere under `node`.
pub fn node_mut<'a>(
    node: &'a mut stb_core::kn5::Node,
    name: &str,
) -> Option<&'a mut stb_core::kn5::Node> {
    if node.name == name {
        return Some(node);
    }
    node.children.iter_mut().find_map(|c| node_mut(c, name))
}

/// Removes every node named `name` under `node`.
pub fn remove_node(node: &mut stb_core::kn5::Node, name: &str) {
    node.children.retain(|c| c.name != name);
    for child in &mut node.children {
        remove_node(child, name);
    }
}
