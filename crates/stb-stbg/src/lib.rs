//! Reads, writes and checks `.stbg` packages: the Godot-native track format Sim Track
//! Builder writes for Formula Libre's renderer (STBG-FR-7 to STBG-FR-12). The format is
//! specified in `docs/stbg/<version>/FORMAT.md`; this crate is engine-free, so the headless
//! Godot plus tool (STBG-22), the editor and the runtime loader share one reading of it.
//!
//! ```no_run
//! let report = stb_stbg::package::check_package(std::path::Path::new("cholla.stbg")).unwrap();
//! for finding in &report.findings {
//!     println!("{finding}");
//! }
//! ```
//!
//! Precision (STBG-3): world positions are f64, geometry is float32 relative to a chunk
//! origin; [`world::WorldOrigin`] is the interface a runtime uses to rebase it.

// Tests are exempt from the function length limit, as in the other crates.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]

pub mod check;
pub mod cli;
pub mod feedback;
pub mod files;
pub mod finding;
pub mod handoff;
pub mod instances;
pub mod layout;
pub mod manifest;
pub mod pack;
pub mod pack_cli;
pub mod pack_io;
pub mod package;
pub mod progress;
pub mod road_surface;
pub mod tool;
pub mod version;
pub mod world;

#[cfg(test)]
mod testing;

/// The manifest's `format` value.
pub const FORMAT_NAME: &str = "stbg";
/// The newest format version this crate reads and writes.
pub const FORMAT_VERSION: &str = "0.3.0";
/// The runtime version this reader stands for, compared with `min_runtime_version`.
pub const READER_VERSION: &str = "0.3.0";
/// The manifest's file name, at the package root.
pub const MANIFEST_FILE: &str = "manifest.json";
/// The extent limit in metres on X and Z (STBG-3: 25 km); the only value 0.1.0 allows.
pub const EXTENT_LIMIT_M: f64 = 25_000.0;
/// The most terrain material slots a package may use (`Terrain3D`'s control map).
pub const MAX_TERRAIN_MATERIALS: usize = 32;
