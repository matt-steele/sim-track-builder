//! The background photo as the UI sees and edits it (T-015, TRK-13): its frame in map
//! coordinates, its image bytes for the texture, loading a new one, the handle drags
//! (move, turn, scale), the two-point scale and the card's settings.
//!
//! Map coordinates are metres with `x` east and `y` south (Godot's 2D canvas); the
//! photo is stored in plan metres with `y` north, as the web app saves it, so every
//! point crossing this boundary has its `y` flipped here and nowhere else.

use stb_core::layout::PlanPoint;
use stb_core::photo::{ImageAsset, Placement};

use super::{Session, describe_error};

/// Handle name: drag to move the photo.
pub const PHOTO_MOVE: &str = "move";
/// Handle name: drag to turn the photo about its centre.
pub const PHOTO_TURN: &str = "turn";
/// Handle name: drag to scale the photo about its centre.
pub const PHOTO_SCALE: &str = "scale";

/// A plan point for map position `at` (`y` flipped).
fn to_plan(at: [f64; 2]) -> PlanPoint {
    (at[0], -at[1])
}

/// The map position of plan point `p` (`y` flipped).
fn to_map(p: PlanPoint) -> [f32; 2] {
    [p.0 as f32, -p.1 as f32]
}

/// Which handle a drag holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Handle {
    /// Moves the photo.
    Move,
    /// Turns it about its centre.
    Turn,
    /// Scales it about its centre.
    Scale,
}

impl Handle {
    /// The handle with UI name `name`.
    fn from_name(name: &str) -> Result<Self, String> {
        match name {
            PHOTO_MOVE => Ok(Self::Move),
            PHOTO_TURN => Ok(Self::Turn),
            PHOTO_SCALE => Ok(Self::Scale),
            other => Err(format!("unknown photo handle `{other}`")),
        }
    }
}

/// A handle drag in progress: each step is measured from where it began, so steps
/// never pile up rounding error.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PhotoDrag {
    /// Which handle.
    handle: Handle,
    /// The placement when the drag began.
    start: Placement,
    /// Plan point under the pointer when the drag began.
    from: PlanPoint,
}

/// The photo for the map and the card.
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoView {
    /// Id of its image, which changes whenever the image does (for texture caching).
    pub asset_id: String,
    /// Corners in map metres: bottom-left, bottom-right, top-right, top-left of the
    /// upright photo, so texture coordinates (0,1), (1,1), (1,0), (0,0) fit them.
    pub corners: [[f32; 2]; 4],
    /// Centre in map metres.
    pub centre: [f32; 2],
    /// Width on the ground, metres.
    pub width_m: f64,
    /// Turn, degrees counter-clockwise on the map.
    pub rotation_deg: f64,
    /// How solid it is drawn, 0 to 1.
    pub opacity: f64,
    /// True while moving, turning and scaling are locked.
    pub locked: bool,
    /// True while it is hidden.
    pub hidden: bool,
    /// True when the file holds its image (a missing one draws nothing).
    pub has_image: bool,
}

impl Session {
    /// The background photo, or `None` when the track has none.
    #[must_use]
    pub fn photo_view(&self) -> Option<PhotoView> {
        let photo = self.editor.document().photo()?;
        let p = &photo.placement;
        Some(PhotoView {
            asset_id: p.asset_id.clone(),
            corners: p.corners().map(to_map),
            centre: to_map(p.centre()),
            width_m: p.width_m,
            rotation_deg: p.rotation_rad.to_degrees(),
            opacity: p.opacity,
            locked: p.locked,
            hidden: p.hidden,
            has_image: photo.image.is_some(),
        })
    }

    /// The photo's media type and encoded bytes, for decoding into a texture; `None`
    /// with no photo, no image, or damaged data.
    #[must_use]
    pub fn photo_image(&self) -> Option<(String, Vec<u8>)> {
        let image = self.editor.document().photo()?.image.as_ref()?;
        Some((image.media_type().to_owned(), image.bytes()?))
    }

    /// Adds a photo from encoded `bytes` of `media_type`, `width_px` by `height_px`,
    /// or replaces the one there is; it starts covering the track.
    ///
    /// # Errors
    /// An unsupported or oversized image, or a size of zero, as text.
    pub fn load_photo(
        &mut self,
        media_type: &str,
        bytes: &[u8],
        (width_px, height_px): (u32, u32),
    ) -> Result<(), String> {
        // Step 1: the shape comes from the decoded size.
        if width_px == 0 || height_px == 0 {
            return Err("the image has no pixels".to_owned());
        }
        let aspect = f64::from(height_px) / f64::from(width_px);
        // Step 2: embed the bytes and place the photo.
        let image = ImageAsset::from_bytes(media_type, bytes).map_err(describe_error)?;
        let now = self.now();
        self.photo_drag = None;
        self.editor
            .set_photo(image, aspect, now)
            .map_err(describe_error)
    }

    /// Removes the photo.
    ///
    /// # Errors
    /// No photo, as text.
    pub fn remove_photo(&mut self) -> Result<(), String> {
        let now = self.now();
        self.photo_drag = None;
        self.editor.remove_photo(now).map_err(describe_error)
    }

    /// Starts dragging `handle` from map position `at`.
    ///
    /// # Errors
    /// An unknown handle, no photo, or a locked photo, as text.
    pub fn begin_photo_drag(&mut self, handle: &str, at: [f64; 2]) -> Result<(), String> {
        // Check everything before remembering the drag.
        let handle = Handle::from_name(handle)?;
        let photo = self
            .editor
            .document()
            .photo()
            .ok_or_else(|| "the track has no background photo".to_owned())?;
        if photo.placement.locked {
            return Err("the photo is locked; unlock it to move, turn or scale it".to_owned());
        }
        self.photo_drag = Some(PhotoDrag {
            handle,
            start: photo.placement.clone(),
            from: to_plan(at),
        });
        Ok(())
    }

    /// Continues the drag to map position `at`. One drag is one undo step.
    ///
    /// # Errors
    /// No drag in progress, or a refused edit, as text.
    pub fn drag_photo_to(&mut self, at: [f64; 2]) -> Result<(), String> {
        let drag = self
            .photo_drag
            .clone()
            .ok_or_else(|| "no photo handle is being dragged".to_owned())?;
        let to = to_plan(at);
        let now = self.now();
        let result = match drag.handle {
            Handle::Move => self.editor.move_photo(drag.start.moved(drag.from, to), now),
            Handle::Turn => self
                .editor
                .turn_photo(drag.start.turned(drag.from, to), now),
            Handle::Scale => self
                .editor
                .scale_photo(drag.start.scaled(drag.from, to), now),
        };
        result.map_err(describe_error)
    }

    /// Ends the drag in progress, if any.
    pub fn end_photo_drag(&mut self) {
        self.photo_drag = None;
    }

    /// Whether a handle drag is in progress.
    #[must_use]
    pub fn photo_dragging(&self) -> bool {
        self.photo_drag.is_some()
    }

    /// The two-point scale (T-015): map positions `a` and `b` mark two features on
    /// the photo that are really `distance_m` apart; the photo scales about `a`.
    ///
    /// # Errors
    /// No photo, a locked photo, marks too close, or a result out of range, as text.
    pub fn scale_photo_by_marks(
        &mut self,
        a: [f64; 2],
        b: [f64; 2],
        distance_m: f64,
    ) -> Result<(), String> {
        let now = self.now();
        self.editor
            .scale_photo_by_marks((to_plan(a), to_plan(b)), distance_m, now)
            .map_err(describe_error)
    }

    /// Sets the photo's opacity. One slider drag is one undo step.
    ///
    /// # Errors
    /// No photo or an opacity out of range, as text.
    pub fn set_photo_opacity(&mut self, opacity: f64) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_photo_opacity(opacity, now)
            .map_err(describe_error)
    }

    /// Locks or unlocks the photo's placement.
    ///
    /// # Errors
    /// No photo, as text.
    pub fn set_photo_locked(&mut self, locked: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_photo_locked(locked, now)
            .map_err(describe_error)
    }

    /// Hides or shows the photo.
    ///
    /// # Errors
    /// No photo, as text.
    pub fn set_photo_hidden(&mut self, hidden: bool) -> Result<(), String> {
        let now = self.now();
        self.editor
            .set_photo_hidden(hidden, now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
