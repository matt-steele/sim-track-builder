//! The drivable road surface read back from a track's `.kn5` files, for checks
//! that need heights under a point: banking (twist), pit crossover clearance,
//! ground gaps and spawn heights.
//!
//! The probe itself lives in the core ([`stb_core::kn5::probe`]) so the exporter
//! reads heights exactly as these checks do; this module keeps the validator's
//! name for it.

pub use stb_core::kn5::probe::{CELL_M, SurfaceProbe as RoadSurface, is_ground_mesh, is_road_mesh};
