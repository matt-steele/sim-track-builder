//! Joining the parts of a pit lane into one built lane (T-039): entry taper and
//! blend, body, exit blend and taper, then the boxes, limiter and warnings.

use super::blend::{blend_curve, min_radius_m};
use super::build::{
    EaseOn, MIN_BLEND_RADIUS_M, Raw, flared_taper, place_boxes, push, push_eased, push_flared,
    resample, running, settled_into_area,
};
use super::crossing::{crossing_warnings, find_crossings, steer_shallow};
use super::ends::{Parts, parts};
use std::ops::Range;

use super::flare::{self, narrow_by_flare};
use super::shape::{PitPart, PitShape, PitShapeError, PitWarning};
use super::spec::{Merge, PitEnd, PitLaneSpec};
use crate::layout::{Layout, PlanPoint};

/// The pit lane's two blends, as drawn, for the radius check.
struct Blends {
    /// From the entry taper to the body.
    entry: Vec<PlanPoint>,
    /// From the body to the exit taper.
    exit: Vec<PlanPoint>,
}

/// The raw points of the whole lane, its two blends, and the parts they came from.
fn join(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<(Vec<Raw>, Blends, Parts), PitShapeError> {
    let parts = parts(spec, ids, track)?;
    let (body, ends, (entry_s, exit_s)) = (&parts.body, parts.ends, parts.merge_s);
    let (first, last) = (body.samples[0], body.samples[body.samples.len() - 1]);
    // The spec with its tapers held to the run to the body (T-243).
    let spec = &parts.spec;
    let (e, x) = (&spec.entry, &spec.exit);
    let blends = Blends {
        entry: blend_curve(ends.entry.0, ends.entry.1, &e.points),
        exit: blend_curve(ends.exit.0, ends.exit.1, &x.points),
    };
    // Entry: along the track edge for the taper, then blend into the body's start.
    let mut raw = Vec::new();
    let (entry_half, exit_half) = (e.width_m / 2.0, x.width_m / 2.0);
    let entry_taper = flared_taper(
        track,
        (entry_s, entry_s + e.taper_m),
        e.at.side,
        entry_half,
        e.flare_m,
    );
    push_flared(&mut raw, &entry_taper, PitPart::Entry);
    let entry_rows_from = raw.len();
    let entry_ease = EaseOn::Last(e.area_taper_m);
    push_eased(
        &mut raw,
        &settled_into_area(&blends.entry, e.area_offset_m, entry_ease),
        (entry_half, first.half_width),
        (entry_ease, PitPart::Entry),
    );
    let entry_rows = entry_rows_from..raw.len();
    for sample in &body.samples {
        push(
            &mut raw,
            &[(sample.pose.x, sample.pose.y)],
            sample.half_width,
            PitPart::Body,
        );
    }
    // Exit: blend from the body's end to the taper, then along the track edge to the merge.
    let exit_ease = EaseOn::First(x.area_taper_m);
    let exit_rows_from = raw.len();
    push_eased(
        &mut raw,
        &settled_into_area(&blends.exit, x.area_offset_m, exit_ease),
        (last.half_width, exit_half),
        (exit_ease, PitPart::Exit),
    );
    let exit_taper = exit_taper(track, x, exit_s);
    let exit_rows = exit_rows_from..raw.len();
    push_flared(&mut raw, &exit_taper, PitPart::Exit);
    keep_flares_opening(&mut raw, spec, (entry_rows, exit_rows));
    Ok((raw, blends, parts))
}

/// An exit's taper, driven toward its merge: built from the merge outward, then reversed.
fn exit_taper(track: &Layout, x: &Merge, exit_s: f64) -> Vec<(PlanPoint, f64)> {
    let mut points = flared_taper(
        track,
        (exit_s, exit_s - x.taper_m),
        x.at.side,
        x.width_m / 2.0,
        x.flare_m,
    );
    points.reverse();
    points
}

/// A flare longer than a taper goes on opening along the blend beside it (T-224):
/// narrows the `(entry, exit)` blend rows of `raw` by what is left of each flare.
fn keep_flares_opening(raw: &mut [Raw], spec: &PitLaneSpec, rows: (Range<usize>, Range<usize>)) {
    let (from_start, from_end) = (flare::from_start(raw), flare::from_end(raw));
    let (e, x) = (&spec.entry, &spec.exit);
    narrow_by_flare(
        raw,
        rows.0,
        |i| from_start[i],
        (e.flare_m, e.width_m / 2.0),
        e.at.side.sign(),
    );
    narrow_by_flare(
        raw,
        rows.1,
        |i| from_end[i],
        (x.flare_m, x.width_m / 2.0),
        x.at.side.sign(),
    );
}

/// The warnings that do not need the boxes or the crossings: tight blends.
fn shape_warnings(blends: &Blends) -> Vec<PitWarning> {
    let mut warnings = Vec::new();
    for (end, points) in [(PitEnd::Entry, &blends.entry), (PitEnd::Exit, &blends.exit)] {
        let radius_m = min_radius_m(points);
        if radius_m < MIN_BLEND_RADIUS_M {
            warnings.push(PitWarning::TightBlend { end, radius_m });
        }
    }
    warnings
}

/// Builds `spec` on the main track `track`, whose element ids are `ids`, and works
/// out for each shallow crossing the Leave angle that would steer it square (T-214).
///
/// # Errors
/// [`PitShapeError`] when a place names a missing element or the body cannot be built.
pub fn build_pit(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<PitShape, PitShapeError> {
    // Step 1: the lane as asked, with its plain warnings.
    let mut shape = build_plain(spec, ids, track)?;
    // Step 2: fill in the steering advice on each shallow-crossing warning.
    steer_shallow(&mut shape, spec, ids, track);
    Ok(shape)
}

/// Builds `spec` on `track` without the steering advice, so the steering itself can
/// rebuild the lane with other Leave angles.
///
/// # Errors
/// [`PitShapeError`] when a place names a missing element or the body cannot be built.
pub(super) fn build_plain(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<PitShape, PitShapeError> {
    let (raw, blends, parts) = join(spec, ids, track)?;
    // The tapers as built, which may be shorter than asked.
    let spec = &parts.spec;
    let (entry_track_s, exit_track_s) = parts.merge_s;
    let body = &parts.body;
    // Where the body starts and ends along the joined lane.
    let along = running(&raw);
    let first_body = raw
        .iter()
        .position(|r| r.part == PitPart::Body)
        .unwrap_or(0);
    let last_body = raw
        .iter()
        .rposition(|r| r.part == PitPart::Body)
        .unwrap_or(0);
    let (body_start_s, body_end_s) = (along[first_body], along[last_body]);
    let samples = resample(&raw);
    let length_m = samples[samples.len() - 1].s;
    let mut shape = PitShape {
        samples,
        length_m,
        body_start_s,
        element_starts: body
            .element_starts
            .iter()
            .map(|s| body_start_s + s)
            .collect(),
        body_end_s,
        entry_track_s,
        exit_track_s,
        boxes: Vec::new(),
        limiter: (
            (body_start_s + spec.limiter.start_m).clamp(0.0, length_m),
            (body_end_s + spec.limiter.end_m).clamp(0.0, length_m),
        ),
        warnings: shape_warnings(&blends),
        crossings: Vec::new(),
    };
    // Where the lane passes over the track, and whether its ramps fit (T-086).
    shape.warnings.extend(parts.shortened.clone());
    shape.crossings = find_crossings(&shape.samples, track, spec);
    let ramps = crossing_warnings(&shape.samples, &shape.crossings, track);
    shape.warnings.extend(ramps);
    shape.boxes = place_boxes(spec, &shape);
    if shape.boxes.len() < spec.boxes.count {
        shape.warnings.push(PitWarning::BoxesDontFit {
            fit: shape.boxes.len(),
            wanted: spec.boxes.count,
        });
    }
    Ok(shape)
}

#[cfg(test)]
mod offset_tests;
#[cfg(test)]
mod tests;
