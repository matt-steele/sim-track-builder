//! Auto-place (T-272): fills a track with decor by the rules real circuits follow, so
//! the person starts from a sensible set and edits it by hand. It is the Rust port of the
//! Blender stage's old `props` placement, with the rules kept in [`PlacementRules`].
//!
//! The pieces, each engine-free:
//! - [`RoadView`]: the road edges by distance, its corners, the start line and pit side.
//! - [`slots`]: where each rule wants an item (a distance, a side, which way it faces).
//! - [`fit`]: the first spot out from the road edge that keeps clear of everything.
//! - [`place_all`]: every rule in priority order, giving ordinary decor items.
//! - [`make_plan`]: which existing items are kept, which are replaced, which are added,
//!   so the editor can show the counts before it changes anything.
//!
//! Only items made by Auto-place and not touched since (`origin` auto, unlocked) are ever
//! replaced; anything the person moved, edited or locked stays.

mod fit;
mod place;
mod plan;
mod road;
mod rules;
mod slots;
mod vec2;

pub use fit::{Fitted, PlacementSite, Rect, fit_along, fit_at};
pub use place::{Placed, Placement, place_all};
pub use plan::{
    AutoPlacePlan, face_text, footprint_of, make_plan, plan_counts, replaceable, structure_of,
};
pub use road::{Corner, Frame, RoadView, Station};
pub use rules::{
    BoardRules, ConeRules, GantryRules, GrandstandRules, HoardingRules, MarshalRules,
    PlacementRules, PoleRules, Rule, TecproRules,
};
pub use slots::{Facing, Slot, all_slots};
pub use vec2::Point;
