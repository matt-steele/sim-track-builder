//! Profile slices in the document: where each sits, its cross-section, the
//! default profile for a track without slices, resolving them onto the built
//! layout, and their save fields.
//!
//! Each slice is anchored to an element by a [`Station`], like elevation points,
//! so editing other elements never moves it. The edits are in `profile_edit.rs`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use super::document::Document;
use super::elevation::{ends_for, lap_s};
use crate::layout::{Layout, Station};
use crate::surface::{
    CrossProfile, CurveError, Pivot, ProfileAnchor, ProfileBlend, ProfileCurve, ProfilePoint,
    ProfilePreset, ProfiledSurface, check_points,
};

/// Save field holding the profile slices. The web app keeps it as an unknown field.
pub const PROFILE_FIELD: &str = "profileSlices";
/// Save field holding the default profile, when it is not flat.
pub const DEFAULT_PROFILE_FIELD: &str = "defaultProfile";
/// Prefix of profile slice ids (`v1`, `v2`, ...).
pub(super) const PROFILE_ID_PREFIX: &str = "v";

/// A cross-section as the user edits it: points across the road and a pivot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileShape {
    /// Points from the left edge (`u` = −1) to the right edge (`u` = +1).
    pub points: Vec<ProfilePoint>,
    /// Where the shape is pinned to the elevation baseline.
    #[serde(default)]
    pub pivot: Pivot,
}

impl ProfileShape {
    /// A preset's points, pinned at the centre.
    #[must_use]
    pub fn preset(preset: ProfilePreset) -> Self {
        Self {
            points: preset.points(),
            pivot: Pivot::Centre,
        }
    }

    /// The preset these points match exactly, if any.
    #[must_use]
    pub fn matching_preset(&self) -> Option<ProfilePreset> {
        ProfilePreset::ALL
            .into_iter()
            .find(|p| p.points() == self.points)
    }

    /// Whether the shape builds (see [`check_points`]).
    #[must_use]
    pub fn is_valid(&self) -> bool {
        check_points(&self.points).is_ok()
    }

    /// The shape on the shared columns. An invalid shape (which edits never make)
    /// is flat, so a hand-edited file can never break the road.
    #[must_use]
    pub fn columns(&self) -> CrossProfile {
        ProfileCurve::new(&self.points, self.pivot).map_or(CrossProfile::FLAT, |c| c.columns())
    }

    /// The same shape seen from the other direction: left and right swap.
    #[must_use]
    pub fn mirrored(&self) -> Self {
        // Reverse the order so the points still run left to right.
        let points = self
            .points
            .iter()
            .rev()
            .map(|p| ProfilePoint { u: -p.u, h: p.h })
            .collect();
        let pivot = match self.pivot {
            Pivot::Centre => Pivot::Centre,
            Pivot::LeftEdge => Pivot::RightEdge,
            Pivot::RightEdge => Pivot::LeftEdge,
        };
        Self { points, pivot }
    }
}

impl Default for ProfileShape {
    /// Flat, pinned at the centre (approved choice 4).
    fn default() -> Self {
        Self::preset(ProfilePreset::Flat)
    }
}

/// One profile slice: a place on the lap and the road's cross-section there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileSlice {
    /// Unique id within the document.
    pub id: String,
    /// Where it sits: an element and a fraction along it.
    #[serde(flatten)]
    pub at: Station,
    /// The cross-section.
    #[serde(flatten)]
    pub shape: ProfileShape,
}

/// The slices as anchors on `layout`, in lap order. Slices whose element is
/// missing are skipped, and a slice at exactly the place of an earlier one is
/// dropped, so the result always makes a valid blend.
#[must_use]
pub fn resolve_slices(
    slices: &[ProfileSlice],
    ids: &[String],
    layout: &Layout,
) -> Vec<ProfileAnchor> {
    // Resolve, sort by distance, then drop repeats of one place.
    let mut anchors: Vec<ProfileAnchor> = slices
        .iter()
        .filter_map(|v| {
            lap_s(&v.at, ids, layout).map(|s| ProfileAnchor {
                s,
                profile: v.shape.columns(),
            })
        })
        .collect();
    anchors.sort_by(|a, b| a.s.total_cmp(&b.s));
    anchors.dedup_by(|later, earlier| later.s.total_cmp(&earlier.s).is_eq());
    anchors
}

/// Takes the profile slices out of a save's extra fields when they read, every
/// slice sits on one of `ids` and every shape builds. Otherwise the field stays in
/// the extras untouched, so saving writes it back exactly as it was read.
pub(super) fn take_slices(extras: &mut Map<String, Value>, ids: &[String]) -> Vec<ProfileSlice> {
    // Read the field; any problem leaves it as an extra.
    let Some(Ok(slices)) = extras
        .get(PROFILE_FIELD)
        .map(|v| serde_json::from_value::<Vec<ProfileSlice>>(v.clone()))
    else {
        return Vec::new();
    };
    let fits = slices.iter().all(|v| {
        ids.contains(&v.at.element) && (0.0..=1.0).contains(&v.at.fraction) && v.shape.is_valid()
    });
    if !fits {
        return Vec::new();
    }
    extras.remove(PROFILE_FIELD);
    slices
}

/// Takes the default profile out of a save's extra fields when it reads and builds;
/// otherwise it stays an extra and the default is flat.
pub(super) fn take_default(extras: &mut Map<String, Value>) -> ProfileShape {
    // Same rule as the slices: only a usable value leaves the extras.
    match extras
        .get(DEFAULT_PROFILE_FIELD)
        .map(|v| serde_json::from_value::<ProfileShape>(v.clone()))
    {
        Some(Ok(shape)) if shape.is_valid() => {
            extras.remove(DEFAULT_PROFILE_FIELD);
            shape
        }
        _ => ProfileShape::default(),
    }
}

impl Document {
    /// The profile slices, in the order they were added.
    #[must_use]
    pub fn profile_slices(&self) -> &[ProfileSlice] {
        &self.slices
    }

    /// The shape used everywhere when there are no slices.
    #[must_use]
    pub fn default_profile(&self) -> &ProfileShape {
        &self.default_profile
    }

    /// The whole road surface on `layout` (this document's built layout): the
    /// elevation baseline with the blended profile on top.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn road_surface(&self, layout: &Layout) -> Result<ProfiledSurface, CurveError> {
        // Baseline first, then the profile blend over the same lap.
        let blend = ProfileBlend::new(
            &resolve_slices(&self.slices, &self.ids, layout),
            self.default_profile.columns(),
            ends_for(layout),
        )?;
        Ok(ProfiledSurface::new(
            self.elevation_baseline(layout)?,
            blend,
        ))
    }

    /// Writes the slices and a non-flat default profile into a save. Both are
    /// left out when unused, so tracks without profiles save as before.
    pub(super) fn write_profile(&self, save: &mut Map<String, Value>) {
        if !self.slices.is_empty() {
            save.insert(PROFILE_FIELD.to_owned(), json!(self.slices));
        }
        if self.default_profile != ProfileShape::default() {
            save.insert(
                DEFAULT_PROFILE_FIELD.to_owned(),
                json!(self.default_profile),
            );
        }
    }
}

#[cfg(test)]
mod tests;
