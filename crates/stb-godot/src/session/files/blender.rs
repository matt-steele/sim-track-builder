//! The Blender Toolkit packet as an export job (T-244).

use stb_core::export::{ExportSpec, write_files};

use super::{BUILD_STEP, ExportJob, ExportReport, WRITE_STEP, now_iso, step_failure};

impl ExportJob {
    /// Builds the packet from a photo-free copy of the layout and writes it to
    /// `<out_dir>/<id>_blender/`, reporting that folder.
    ///
    /// # Errors
    /// The reason, as text for the UI: a build or write failure.
    pub(super) fn run_blender(self) -> Result<ExportReport, String> {
        // Step 1: the export settings, with the track's name when it has one.
        let mut spec = ExportSpec::new(&self.id);
        if !self.name.is_empty() {
            spec.display_name.clone_from(&self.name);
        }
        // Step 2: build the packet, then write its files.
        let packet = self
            .editor
            .build_blender_packet(&spec, &self.name, &now_iso())
            .map_err(|e| step_failure(BUILD_STEP, &e))?;
        let folder =
            write_files(&self.out_dir, &packet.files).map_err(|e| step_failure(WRITE_STEP, &e))?;
        Ok(ExportReport {
            folder: folder.display().to_string(),
            note: packet.note,
        })
    }
}

#[cfg(test)]
mod tests;
