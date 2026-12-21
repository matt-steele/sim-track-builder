//! Engine-free core of the sim track builder.
//!
//! This crate owns everything that must be fast or exact: track geometry,
//! mesh generation and the AC1 writers (`.kn5`, `.ai`, `.ini`, DDS). It has no
//! Godot dependency, so the same code runs inside the Godot app (through the
//! `stb-godot` extension), in the `stb-export` command-line exporter, and in tests.

// Tests are exempt from the function length limit, as in the TypeScript lint rules.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]

/// Version of the core crate, reported by the CLI and the Godot app's about box.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub mod acdata;
pub mod biome;
pub mod camera_path;
pub mod dem;
pub mod details;
pub mod editor;
pub mod export;
pub mod grid;
pub mod ground;
pub mod handle;
pub mod kerb;
pub mod kn5;
pub mod layout;
pub mod line;
pub mod math;
pub mod mesh;
pub mod naming;
pub mod performance;
pub mod photo;
pub mod pit;
pub mod presets;
pub mod scene;
pub mod scenery;
pub mod shading;
pub mod site_photo;
pub mod sky;
pub mod surface;
pub mod terrain;
pub mod terrain_fields;
pub mod terrain_fit;
pub mod texture;
pub mod timing;
pub mod track;
pub mod trim;
pub mod wall;
pub mod wear;

#[cfg(test)]
mod tests {
    use super::VERSION;

    #[test]
    fn version_is_set() {
        // The version comes from Cargo, so it should never be empty.
        assert!(!VERSION.is_empty());
    }
}
