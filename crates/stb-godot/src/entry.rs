//! The extension's entry point, registered with Godot through `stb.gdextension`.
//! Kept in its own file so the `unsafe impl` that gdext requires is the only code where
//! unsafe is allowed (the macro drops attributes on the impl itself).

#![allow(unsafe_code)]

use godot::prelude::*;

/// The extension library type Godot initialises.
struct StbExtension;

#[gdextension]
unsafe impl ExtensionLibrary for StbExtension {}
