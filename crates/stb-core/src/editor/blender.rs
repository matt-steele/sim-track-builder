//! What the Blender Toolkit packet needs from the editor (T-244): a copy of the track
//! with its background photo and everything derived from it taken out, and the
//! contract document for an export of that copy.

use super::photo::PHOTO_FIELD;
use super::state::Editor;
use crate::editor::BuiltTrack;
use crate::export::{ExportError, ExportSpec, Intermediate, intermediate};
use crate::texture::GroundMaterial;

/// The ground a track gets in a packet when it used the site photo: the library's
/// withered grass, which suits the desert tracks the photo ground is used for.
pub const PHOTO_FREE_GROUND: GroundMaterial = GroundMaterial::Scrub;

impl Editor {
    /// A copy of the track that carries no background photo and nothing made from one:
    /// the photo and every embedded image are gone, and a ground that took its colour
    /// from the photo becomes [`PHOTO_FREE_GROUND`]. The packet is built from this copy,
    /// so no aerial imagery can reach it (the photo may not be licensed for sharing).
    #[must_use]
    pub fn photo_free(&self) -> Self {
        // Step 1: a copy without the undo history.
        let mut copy = self.export_snapshot();
        // Step 2: the photo, its placement field and every embedded image.
        copy.doc.photo = None;
        copy.doc.meta.scenario_extras.remove(PHOTO_FIELD);
        copy.doc.meta.assets = None;
        // Step 3: a ground coloured from the photo falls back to a library material.
        if copy.doc.ground_material.needs_photo() {
            copy.doc.ground_material = PHOTO_FREE_GROUND;
        }
        copy
    }

    /// The photo-free copy, the track folder built from it and the contract document
    /// written from that same build.
    fn build_free(
        &self,
        spec: &ExportSpec,
    ) -> Result<(Self, BuiltTrack, Intermediate), ExportError> {
        // Step 1: build the photo-free copy, keeping the road and scene it was built from.
        let free = self.photo_free();
        let (built, detail) = free.build_export_detailed(spec)?;
        // Step 2: write the contract from that same build.
        let contract = intermediate(&free, &built, &detail)?;
        Ok((free, built, contract))
    }

    /// The track folder and the contract document for the Blender Toolkit, from the
    /// photo-free copy of the track.
    ///
    /// # Errors
    /// [`ExportError`] naming the stage that failed.
    pub fn build_intermediate(
        &self,
        spec: &ExportSpec,
    ) -> Result<(BuiltTrack, Intermediate), ExportError> {
        let (_, built, contract) = self.build_free(spec)?;
        Ok((built, contract))
    }
}

#[cfg(test)]
mod tests;
