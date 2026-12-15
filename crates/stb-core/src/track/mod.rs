//! Track centrelines: the sampled path every mesh, dummy and data file is built from.
//!
//! A [`CentrelineSource`] turns a track description into a [`Centreline`].
//! The M2 spike has one source, the flat [`OvalSpec`]; the element-based
//! geometry core ported from TypeScript in M3 will be another.

mod centreline;
mod oval;

pub use centreline::{
    Centreline, CentrelineError, CentrelineSource, DEFAULT_MAX_STEP_M, DEFAULT_TOLERANCE_M, Frame,
    ThinSpec,
};
pub use oval::{OvalError, OvalSpec, Turn};
