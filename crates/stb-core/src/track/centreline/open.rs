//! Open roads (T-071): a centreline from A to B that does not join its ends, as a
//! point-to-point track's road is.

use super::{Centreline, CentrelineError, Frame};

impl Centreline {
    /// An open road from its first frame to its last (T-071): its length is the last
    /// frame's distance, and it does not join back to the start.
    ///
    /// # Errors
    /// [`CentrelineError::Empty`] with fewer than two frames,
    /// [`CentrelineError::BadLength`] if the last distance is not a positive finite number, or
    /// [`CentrelineError::BadDistances`] unless the distances start at 0 and never decrease.
    pub fn open(frames: Vec<Frame>) -> Result<Self, CentrelineError> {
        // An open road needs two ends with some length between them.
        let (Some(first), Some(last)) = (frames.first(), frames.last()) else {
            return Err(CentrelineError::Empty);
        };
        if frames.len() < 2 {
            return Err(CentrelineError::Empty);
        }
        let length = last.distance;
        if !(length.is_finite() && length > 0.0) {
            return Err(CentrelineError::BadLength);
        }
        let sorted = frames
            .windows(2)
            .all(|pair| pair[0].distance <= pair[1].distance);
        // The first distance is set to 0 exactly by whoever measures the frames (as
        // `Self::new` requires of a lap), not computed, so an exact test is the contract.
        if !(sorted && first.distance == 0.0) {
            return Err(CentrelineError::BadDistances);
        }
        Ok(Self {
            frames,
            length,
            open: true,
        })
    }

    /// A centreline of the same kind and length as this one (a loop or an open road)
    /// with `frames` in place of its own, such as the same frames raised onto a surface.
    ///
    /// # Errors
    /// As [`Self::new`] or [`Self::open`] for frames that do not fit.
    pub fn with_frames(&self, frames: Vec<Frame>) -> Result<Self, CentrelineError> {
        // An open road's length is its last frame, so it must still end there.
        if self.open {
            Self::open(frames)
        } else {
            Self::new(frames, self.length)
        }
    }

    /// Whether this is an open road (T-071) rather than a closed lap.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// The number of steps from one frame to the next: one per frame on a loop (the
    /// last joins the first), one fewer on an open road.
    #[must_use]
    pub fn steps(&self) -> usize {
        if self.open {
            self.frames.len() - 1
        } else {
            self.frames.len()
        }
    }
}
