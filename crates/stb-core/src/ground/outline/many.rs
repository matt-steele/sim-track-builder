//! Resolving every area's outline at once, side by side (T-163).

use super::{AreaError, AreaOutline, outline};
use crate::ground::RunoffArea;
use crate::kerb::KerbBands;
use crate::layout::Layout;
use crate::surface::RoadSurface;

/// Every area resolved, in order, as [`outline`]; each one fails or succeeds on its own.
/// Areas are resolved apart from each other, so they are split into runs worked on
/// side by side on up to [`std::thread::available_parallelism`] threads (T-163),
/// which end before this returns.
///
/// # Panics
/// Only if resolving an area panics; the panic is carried to the caller.
#[must_use]
pub fn outlines(
    areas: &[RunoffArea],
    ids: &[String],
    layout: &Layout,
    surface: &(dyn RoadSurface + Sync),
    kerbs: &KerbBands,
) -> Vec<Result<AreaOutline, AreaError>> {
    let threads = std::thread::available_parallelism()
        .map_or(1, std::num::NonZero::get)
        .clamp(1, areas.len().max(1));
    let run = areas.len().div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        let workers: Vec<_> = areas
            .chunks(run)
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|a| outline(a, ids, layout, surface, kerbs))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        let mut all = Vec::with_capacity(areas.len());
        for worker in workers {
            match worker.join() {
                Ok(done) => all.extend(done),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        all
    })
}
