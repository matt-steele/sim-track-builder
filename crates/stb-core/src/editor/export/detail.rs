//! The resolved road and scene behind a built export, kept for the contract document
//! that the Blender Toolkit reads (T-244). A plain export drops it at once.

use crate::export::ExportSpec;
use crate::surface::ProfiledSurface;
use crate::track::Centreline;

/// What an export was built from, after the editor fitted it to the layout.
#[derive(Debug)]
pub struct ExportDetail {
    /// The exported lap: thinned frames from the start line, on the raised road.
    pub road: Centreline,
    /// The racing line the export's AI drives on that lap (T-204 loads, g export).
    pub ai_line: Centreline,
    /// The settings and scene the files were built from (kerbs, pit lane, timing).
    pub spec: ExportSpec,
    /// The road's elevation and profile, for resolving things that sit on it.
    pub surface: ProfiledSurface,
}

impl ExportDetail {
    /// The detail of an export built from `road`, its racing line `ai_line` and `spec`
    /// on `surface`.
    #[must_use]
    pub fn new(
        road: Centreline,
        ai_line: Centreline,
        spec: ExportSpec,
        surface: ProfiledSurface,
    ) -> Self {
        Self {
            road,
            ai_line,
            spec,
            surface,
        }
    }
}

#[cfg(test)]
mod tests;
