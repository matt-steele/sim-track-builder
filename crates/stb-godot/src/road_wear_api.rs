//! `RoadWear`: the 3D preview's road wear (T-175) as `GDScript` sees it. Like the
//! other bridges this only converts types; the logic is in [`crate::road_wear`], and
//! the `GDScript` tests cover this file.

use crate::TrackSession;
use crate::road_wear::WearQueue;
use crate::shading_view::PREVIEW_TEXTURE_SIDE;
use godot::prelude::*;

/// The road's macro image with its wear, made on a worker thread. Call `request`
/// after each edit, then `poll` each frame and redraw the road's macro when it is true.
#[derive(GodotClass)]
#[class(base=RefCounted, init)]
pub struct RoadWear {
    /// The engine-free worker and its newest image.
    queue: WearQueue,
}

#[godot_api]
impl RoadWear {
    /// Asks for `track`'s wear as an export of `side` pixels paints it (a negative
    /// side means the preview's size), replacing a request not yet started.
    #[func]
    fn request(&mut self, track: Gd<TrackSession>, side: i64) {
        let side = u32::try_from(side).unwrap_or(PREVIEW_TEXTURE_SIDE);
        self.queue.request(track.bind().session.editor(), side);
    }

    /// Takes the newest finished image: true when it changed, so redraw the road's macro.
    #[func]
    fn poll(&mut self) -> bool {
        self.queue.poll()
    }

    /// Waits for the image on its way and takes it, as `poll` does (tests, screenshots).
    #[func]
    fn finish(&mut self) -> bool {
        self.queue.finish()
    }

    /// The newest image as `width`, `height` and `rgba`, or empty with none (an open
    /// section, or a lap that does not export): then draw the plain macro.
    #[func]
    fn image_rgba(&self) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(image) = self.queue.image() {
            d.set("width", i64::from(image.width()));
            d.set("height", i64::from(image.height()));
            d.set("rgba", &PackedByteArray::from(image.rgba()));
        }
        d
    }
}

#[godot_api(secondary)]
impl RoadWear {
    /// The newest land macro from the site photo (T-218) as `width`, `height`, `rgba` and
    /// its class `mask` (T-241) and the ground it covers (`min_x`, `min_z`, `size_m`), or empty when the ground is
    /// not the site photo: then draw the plain macro.
    #[func]
    fn land_rgba(&self) -> VarDictionary {
        let mut d = VarDictionary::new();
        if let Some(land) = self.queue.land() {
            d.set("width", i64::from(land.image.width()));
            d.set("height", i64::from(land.image.height()));
            d.set("rgba", &PackedByteArray::from(land.image.rgba()));
            // The class mask (T-241), as `width`, `height` and `rgba` of its own.
            let mut mask = VarDictionary::new();
            mask.set("width", i64::from(land.mask.width()));
            mask.set("height", i64::from(land.mask.height()));
            mask.set("rgba", &PackedByteArray::from(land.mask.rgba()));
            d.set("mask", &mask);
            d.set("min_x", land.frame.min_x);
            d.set("min_z", land.frame.min_z);
            d.set("size_m", land.frame.size_m);
        }
        d
    }
}
