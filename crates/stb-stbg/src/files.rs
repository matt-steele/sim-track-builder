//! Access to a package's files, behind a trait so checks run on a folder on disk or on an
//! in-memory package in tests.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

/// Read access to the files of one package, by package-relative path (`meshes/a.glb`).
pub trait PackageFiles {
    /// The file's length in bytes, or `None` when it does not exist.
    fn len(&self, path: &str) -> Option<u64>;

    /// Up to `max` bytes from the start of the file.
    ///
    /// # Errors
    /// When the file cannot be opened or read.
    fn read_prefix(&self, path: &str, max: usize) -> io::Result<Vec<u8>>;
}

/// A package folder on disk.
#[derive(Debug, Clone)]
pub struct DirFiles {
    root: PathBuf,
}

impl DirFiles {
    /// The package at `root`.
    #[must_use]
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    /// The disk path of a package-relative path, or `None` if it tries to leave the package.
    fn resolve(&self, path: &str) -> Option<PathBuf> {
        // Refuse absolute paths, drive prefixes (`C:`), `..`, `.` and empty parts, so a
        // manifest cannot reach outside its folder on any platform; every component must be
        // a plain name, or `join` could replace the root.
        let plain_text =
            !path.contains(['\\', ':']) && path.split('/').all(|p| !matches!(p, "" | "." | ".."));
        let plain_parts = Path::new(path)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
        (plain_text && plain_parts).then(|| self.root.join(path))
    }
}

impl PackageFiles for DirFiles {
    /// The length of a regular file inside the package.
    fn len(&self, path: &str) -> Option<u64> {
        // Only regular files count; a folder of that name does not.
        let meta = std::fs::metadata(self.resolve(path)?).ok()?;
        meta.is_file().then_some(meta.len())
    }

    /// Reads at most `max` bytes, closing the file before returning.
    fn read_prefix(&self, path: &str, max: usize) -> io::Result<Vec<u8>> {
        // Open, read a bounded prefix, and let the handle drop at the end of the scope.
        let disk = self.resolve(path).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "path leaves the package")
        })?;
        let mut bytes = Vec::new();
        File::open(disk)?.take(max as u64).read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// An in-memory package, for tests and for checking a package before it is written.
#[derive(Debug, Clone, Default)]
pub struct MemFiles {
    /// File contents by package-relative path.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl PackageFiles for MemFiles {
    /// The stored length.
    fn len(&self, path: &str) -> Option<u64> {
        self.files.get(path).map(|bytes| bytes.len() as u64)
    }

    /// The first `max` stored bytes.
    fn read_prefix(&self, path: &str, max: usize) -> io::Result<Vec<u8>> {
        // A missing entry reads like a missing file on disk.
        let bytes = self
            .files
            .get(path)
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
        Ok(bytes[..bytes.len().min(max)].to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dir_files_reads_inside_the_package_only() {
        let dir = tempfile::tempdir().expect("temp dir");
        std::fs::create_dir(dir.path().join("meshes")).expect("mkdir");
        std::fs::write(dir.path().join("meshes/a.glb"), b"glTF1234").expect("write");
        let files = DirFiles::new(dir.path());
        assert_eq!(files.len("meshes/a.glb"), Some(8));
        assert_eq!(files.len("meshes"), None);
        assert_eq!(files.len("meshes/../meshes/a.glb"), None);
        assert_eq!(
            files.read_prefix("meshes/a.glb", 4).expect("reads"),
            b"glTF"
        );
        assert!(files.read_prefix("/etc/passwd", 4).is_err());
        assert!(files.read_prefix("meshes/none.glb", 4).is_err());
    }

    #[test]
    fn resolve_refuses_absolute_backslash_and_parent_paths() {
        let files = DirFiles::new(Path::new("pkg"));
        assert_eq!(
            files.resolve("maps/h.exr"),
            Some(PathBuf::from("pkg/maps/h.exr"))
        );
        for bad in [
            "/maps/h.exr",
            "maps\\h.exr",
            "../x",
            "maps//h.exr",
            "C:/Windows/x",
            "C:x",
            "./maps/h.exr",
            "maps/./h.exr",
            "",
        ] {
            assert_eq!(files.resolve(bad), None, "{bad}");
        }
    }

    #[test]
    fn mem_files_behaves_like_a_folder() {
        let mut files = MemFiles::default();
        files.files.insert("instances/a.bin".into(), vec![1, 2, 3]);
        assert_eq!(files.len("instances/a.bin"), Some(3));
        assert_eq!(files.len("instances/b.bin"), None);
        assert_eq!(
            files.read_prefix("instances/a.bin", 2).expect("reads"),
            vec![1, 2]
        );
        assert_eq!(
            files.read_prefix("instances/a.bin", 9).expect("reads"),
            vec![1, 2, 3]
        );
        assert!(files.read_prefix("instances/b.bin", 2).is_err());
    }
}
