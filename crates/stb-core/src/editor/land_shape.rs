//! The land's hold and falloff beside a road fitted to the terrain (T-228, under T-226):
//! the track's default shape, each elevation marker's optional override, and the lookup
//! the land build and the 3D preview share. With no default the land keeps the plain
//! falloff settings (`land_blend`) and no marker's override applies.

use serde_json::{Map, Value, json};

use super::document::{Document, EditError};
use super::elevation::lap_s;
use super::state::Editor;
use crate::layout::{Layout, PlanPoint};
use crate::terrain::{MAX_SHAPE_M, SeamShape, ShapeProfile};

/// Save field holding the default shape. The web app keeps it as an unknown field.
pub const LAND_SHAPE_FIELD: &str = "landShape";
/// Merge key for changes to the default, so one slider drag is one undo step.
const SHAPE_KEY: &str = "land-shape";

/// Takes the default shape out of a save's extra fields when it reads and checks;
/// otherwise none, with the field left in the extras so saving writes it back as read.
pub(super) fn take_land_shape(extras: &mut Map<String, Value>) -> Option<SeamShape> {
    // Read the field; any problem leaves it as an extra.
    let value = extras.get(LAND_SHAPE_FIELD)?;
    let shape = serde_json::from_value::<SeamShape>(value.clone()).ok()?;
    shape.check().ok()?;
    extras.remove(LAND_SHAPE_FIELD);
    Some(shape)
}

/// The hold and falloff at every place along a layout.
#[derive(Debug, Clone)]
pub struct LandShapes<'a> {
    /// The shape at each lap distance.
    profile: ShapeProfile,
    /// The layout, to find the lap distance of a plan point.
    layout: &'a Layout,
}

impl LandShapes<'_> {
    /// The shape at lap distance `s`.
    #[must_use]
    pub fn at_s(&self, s: f64) -> SeamShape {
        self.profile.at(s)
    }

    /// The shape beside the road nearest plan point `p`.
    #[must_use]
    pub fn at_plan(&self, p: PlanPoint) -> SeamShape {
        let (s, _) = self.layout.position_of(p.0, p.1, None);
        self.profile.at(s)
    }
}

impl Document {
    /// The default hold and falloff, or `None` while the land uses the plain falloff.
    #[must_use]
    pub fn land_shape(&self) -> Option<SeamShape> {
        self.land_shape
    }

    /// Sets (or with `None` clears) the default hold and falloff.
    ///
    /// # Errors
    /// [`EditError::BadField`] when a distance is out of range; nothing changes then.
    pub fn set_land_shape(&mut self, shape: Option<SeamShape>) -> Result<(), EditError> {
        if let Some(shape) = shape {
            shape.check().map_err(EditError::BadField)?;
        }
        self.land_shape = shape;
        Ok(())
    }

    /// Sets or clears (`None`) the hold and falloff override of elevation point `id`.
    ///
    /// # Errors
    /// [`EditError::BadField`] for an unknown id or a distance out of range.
    pub fn set_elevation_shape(
        &mut self,
        id: &str,
        hold_m: Option<f64>,
        falloff_m: Option<f64>,
    ) -> Result<(), EditError> {
        for (name, value) in [("hold", hold_m), ("falloff", falloff_m)] {
            if value.is_some_and(|v| !(0.0..=MAX_SHAPE_M).contains(&v)) {
                return Err(EditError::BadField(format!(
                    "the {name} distance must be between 0 m and {MAX_SHAPE_M} m"
                )));
            }
        }
        let point = self
            .elevation
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or_else(|| EditError::BadField(format!("there is no elevation point {id}")))?;
        (point.hold_m, point.falloff_m) = (hold_m, falloff_m);
        // A marker the user has shaped is theirs: a refit must keep it, not replace it.
        point.auto = false;
        Ok(())
    }

    /// The hold and falloff along `layout` (this document's built layout), or `None`
    /// while the land uses the plain falloff.
    #[must_use]
    pub fn land_shapes<'a>(&self, layout: &'a Layout) -> Option<LandShapes<'a>> {
        let default = self.land_shape?;
        // Every marker has its own shape: its overrides over the default.
        let marks = self
            .elevation
            .iter()
            .filter_map(|p| {
                let s = lap_s(&p.at, &self.ids, layout)?;
                let shape = SeamShape {
                    hold_m: p.hold_m.unwrap_or(default.hold_m),
                    falloff_m: p.falloff_m.unwrap_or(default.falloff_m),
                };
                Some((s, shape))
            })
            .collect();
        Some(LandShapes {
            profile: ShapeProfile::new(default, marks, layout.length_m, layout.closed),
            layout,
        })
    }

    /// Writes the default shape into a save, when there is one.
    pub(super) fn write_land_shape(&self, save: &mut Map<String, Value>) {
        if let Some(shape) = self.land_shape {
            save.insert(LAND_SHAPE_FIELD.to_owned(), json!(shape));
        }
    }
}

impl Editor {
    /// The hold and falloff along the current layout; see [`Document::land_shapes`].
    #[must_use]
    pub fn land_shapes(&self) -> Option<LandShapes<'_>> {
        self.document().land_shapes(self.layout())
    }

    /// Sets or clears the default hold and falloff. One slider drag is one undo step.
    ///
    /// # Errors
    /// See [`Document::set_land_shape`].
    pub fn set_land_shape(
        &mut self,
        shape: Option<SeamShape>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        self.apply_surface(Some(SHAPE_KEY), now_ms, |d, _| d.set_land_shape(shape))
    }

    /// Sets or clears the hold and falloff override of elevation point `id`.
    ///
    /// # Errors
    /// See [`Document::set_elevation_shape`].
    pub fn set_elevation_shape(
        &mut self,
        id: &str,
        hold_m: Option<f64>,
        falloff_m: Option<f64>,
        now_ms: u64,
    ) -> Result<(), EditError> {
        let key = format!("{SHAPE_KEY}:{id}");
        self.apply_surface(Some(&key), now_ms, |d, _| {
            d.set_elevation_shape(id, hold_m, falloff_m)
        })
    }
}

#[cfg(test)]
mod tests;
