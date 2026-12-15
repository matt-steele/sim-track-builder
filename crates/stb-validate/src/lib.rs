//! Validates exported AC1 track folders by re-reading every file with our own
//! parsers and checking what Assetto Corsa and Formula Libre are strict about.
//!
//! This is a stand-in for running the sims themselves in CI. It does not prove
//! a track drives, but it catches format mistakes before anyone launches AC.
//!
//! ```no_run
//! use stb_validate::{TrackFolder, Validator};
//! let track = TrackFolder::open(std::path::Path::new("tracks/stb_oval")).unwrap();
//! let report = Validator::builtin().run(&track);
//! print!("{}", report.to_text());
//! ```
//!
//! Add a check (for example one that runs Formula Libre's headless loader) by
//! implementing [`Check`] and passing it to [`Validator::with`].

// Tests are exempt from the function length limit, as in the TypeScript lint rules.
#![cfg_attr(test, allow(clippy::too_many_lines, clippy::float_cmp))]

pub mod check;
pub mod checks;
pub mod cli;
pub mod dds;
pub mod geometry;
pub mod ini;
pub mod output;
pub mod png;
pub mod report;
pub mod road_surface;
pub mod track;
mod validator;

#[cfg(test)]
mod testing;

pub use check::{Check, Finding, Severity};
pub use report::{CheckResult, Report, Status};
pub use track::TrackFolder;
pub use validator::Validator;
