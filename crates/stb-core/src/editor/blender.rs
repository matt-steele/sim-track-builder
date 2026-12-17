//! What the Blender Toolkit packet needs from the editor (T-244): the contract
//! document for an export of the track, and the whole packet around it, aerial photo
//! included.

use super::state::Editor;
use crate::editor::BuiltTrack;
use crate::export::{
    ExportError, ExportSpec, Intermediate, PACKET_FOLDER_SUFFIX, TrackFiles, intermediate,
    packet_files,
};

/// A finished packet: its files and what the build learned about the track.
#[derive(Debug)]
pub struct BlenderPacket {
    /// The packet folder's files; its id names the folder.
    pub files: TrackFiles,
    /// The lap length of the exported road, metres.
    pub length_m: f64,
    /// Advice for the user, such as a grid cut down to fit the longest straight.
    pub note: Option<String>,
}

impl Editor {
    /// The track folder built from the track and the contract document written from
    /// that same build.
    fn build_contract(&self, spec: &ExportSpec) -> Result<(BuiltTrack, Intermediate), ExportError> {
        // Step 1: build the track, keeping the road and scene it was built from.
        let (built, detail) = self.build_export_detailed(spec)?;
        // Step 2: write the contract from that same build.
        let contract = intermediate(self, &built, &detail)?;
        Ok((built, contract))
    }

    /// The track folder and the contract document for the Blender Toolkit.
    ///
    /// # Errors
    /// [`ExportError`] naming the stage that failed.
    pub fn build_intermediate(
        &self,
        spec: &ExportSpec,
    ) -> Result<(BuiltTrack, Intermediate), ExportError> {
        self.build_contract(spec)
    }

    /// The whole Blender Toolkit packet for the track: the contract, its height grid,
    /// the schema, the aerial photo when there is one, the AC zip, the track's save, a README and the checksums.
    /// `name` is the display name the save is written under (empty keeps the file's),
    /// `now` the time it is stamped with (ISO 8601).
    ///
    /// # Errors
    /// [`ExportError`] naming the stage that failed.
    pub fn build_blender_packet(
        &self,
        spec: &ExportSpec,
        name: &str,
        now: &str,
    ) -> Result<BlenderPacket, ExportError> {
        // Step 1: the build, and the save of the very track it was built from.
        let (built, contract) = self.build_contract(spec)?;
        let save = self.document().to_file_text(name, now);
        // Step 2: lay the packet's files out under its own folder name.
        let files = packet_files(&built, &contract, &save)?;
        Ok(BlenderPacket {
            files: TrackFiles {
                id: packet_folder(&built.files.id),
                files,
            },
            length_m: built.length_m,
            note: built.marker_note(),
        })
    }
}

/// The name of the packet folder for track `id`.
fn packet_folder(id: &str) -> String {
    format!("{id}{PACKET_FOLDER_SUFFIX}")
}

#[cfg(test)]
mod tests;
