//! World positions and the chunk grid (STBG-3: stock float32 Godot, f64 world coordinates,
//! chunk-local float32 geometry).
//!
//! [`WorldOrigin`] is the interface the runtime uses to place chunk-local geometry: it
//! subtracts its current origin from a chunk origin in f64 and only then converts to f32,
//! so moving the origin later (origin shifting) needs no format change.

use crate::manifest::{LocalPos, WorldPos};

/// A square on the chunk grid: chunk `(i, k)` covers `x` in `[i*size, (i+1)*size)` and
/// `z` in `[k*size, (k+1)*size)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ChunkCoord {
    /// Column along X.
    pub i: i32,
    /// Row along Z.
    pub k: i32,
}

impl ChunkCoord {
    /// The square that holds world `x`, `z` on a grid of `size` metres.
    #[must_use]
    pub fn containing(x: f64, z: f64, size: f64) -> Self {
        // Floor, so negative positions fall in negative squares.
        Self {
            i: (x / size).floor() as i32,
            k: (z / size).floor() as i32,
        }
    }

    /// The manifest id, `x<i>_z<k>`.
    #[must_use]
    pub fn id(self) -> String {
        format!("x{}_z{}", self.i, self.k)
    }

    /// Reads an id written by [`ChunkCoord::id`]; `None` for anything else.
    #[must_use]
    pub fn parse_id(id: &str) -> Option<Self> {
        // Split `x<i>_z<k>` and read both numbers; re-writing must give the same text.
        let (x, z) = id.strip_prefix('x')?.split_once("_z")?;
        let coord = Self {
            i: x.parse().ok()?,
            k: z.parse().ok()?,
        };
        (coord.id() == id).then_some(coord)
    }

    /// World X and Z of the square's centre on a grid of `size` metres.
    #[must_use]
    pub fn centre(self, size: f64) -> [f64; 2] {
        // Centre = (index + 0.5) * size on each axis.
        [
            (f64::from(self.i) + 0.5) * size,
            (f64::from(self.k) + 0.5) * size,
        ]
    }
}

/// Converts between f64 world positions and f32 positions relative to an origin.
pub trait WorldOrigin {
    /// The current origin in world space.
    fn origin(&self) -> WorldPos;

    /// A world position relative to the origin, as float32. The subtraction is done in f64.
    fn to_local(&self, world: WorldPos) -> LocalPos {
        // Subtract in f64 first, so only the small difference loses precision.
        let o = self.origin();
        [
            (world[0] - o[0]) as f32,
            (world[1] - o[1]) as f32,
            (world[2] - o[2]) as f32,
        ]
    }

    /// A float32 position relative to the origin, back in world space.
    fn to_world(&self, local: LocalPos) -> WorldPos {
        // Widen first, then add.
        let o = self.origin();
        [
            o[0] + f64::from(local[0]),
            o[1] + f64::from(local[1]),
            o[2] + f64::from(local[2]),
        ]
    }
}

/// An origin that stays where it is set: what a chunk is, and what a runtime without
/// origin shifting uses for the whole world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FixedOrigin {
    origin: WorldPos,
}

impl FixedOrigin {
    /// An origin at `origin`.
    #[must_use]
    pub fn new(origin: WorldPos) -> Self {
        Self { origin }
    }

    /// Moves the origin (an origin shift); positions converted afterwards use the new one.
    pub fn shift_to(&mut self, origin: WorldPos) {
        self.origin = origin;
    }
}

impl WorldOrigin for FixedOrigin {
    /// The origin as set.
    fn origin(&self) -> WorldPos {
        self.origin
    }
}

/// Where a chunk's origin sits relative to a viewer origin, as float32: what the runtime
/// gives the engine as the chunk node's position.
#[must_use]
pub fn chunk_offset(viewer: &impl WorldOrigin, chunk_origin: WorldPos) -> LocalPos {
    // Same rule as any position: subtract in f64, then narrow.
    viewer.to_local(chunk_origin)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn containing_floors_into_squares_including_negative_ones() {
        assert_eq!(
            ChunkCoord::containing(0.0, 999.9, 1000.0),
            ChunkCoord { i: 0, k: 0 }
        );
        assert_eq!(
            ChunkCoord::containing(-0.1, 1000.0, 1000.0),
            ChunkCoord { i: -1, k: 1 }
        );
    }

    #[test]
    fn id_and_parse_id_round_trip_and_refuse_other_text() {
        let coord = ChunkCoord { i: -2, k: 3 };
        assert_eq!(coord.id(), "x-2_z3");
        assert_eq!(ChunkCoord::parse_id("x-2_z3"), Some(coord));
        for bad in ["x1z2", "y1_z2", "x01_z2", "x1_z", "x+1_z2", "x1_z2_"] {
            assert_eq!(ChunkCoord::parse_id(bad), None, "{bad}");
        }
    }

    #[test]
    fn centre_is_the_middle_of_the_square() {
        assert_eq!(ChunkCoord { i: -1, k: 2 }.centre(1000.0), [-500.0, 2500.0]);
    }

    #[test]
    fn to_local_keeps_millimetres_far_from_the_world_origin() {
        // 12.4 km out (the edge of a 25 km extent) a direct f32 cast loses about a millimetre;
        // relative to a nearby origin the error is micrometres.
        let origin = FixedOrigin::new([12_000.5, 300.0, -12_000.5]);
        let world = [12_400.123_456_7, 301.5, -12_399.876_543_2];
        let local = origin.to_local(world);
        let back = origin.to_world(local);
        for axis in 0..3 {
            assert!((back[axis] - world[axis]).abs() < 1e-4, "axis {axis}");
        }
    }

    #[test]
    fn shift_to_moves_the_origin_and_chunk_offset_follows_it() {
        let mut viewer = FixedOrigin::new([0.0; 3]);
        assert_eq!(
            chunk_offset(&viewer, [1500.0, 10.0, -500.0]),
            [1500.0, 10.0, -500.0]
        );
        viewer.shift_to([1000.0, 0.0, 0.0]);
        assert_eq!(viewer.origin(), [1000.0, 0.0, 0.0]);
        assert_eq!(
            chunk_offset(&viewer, [1500.0, 10.0, -500.0]),
            [500.0, 10.0, -500.0]
        );
    }
}
