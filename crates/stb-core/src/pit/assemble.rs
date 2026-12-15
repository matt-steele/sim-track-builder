//! Joining the parts of a pit lane into one built lane (T-039): entry taper and
//! blend, body, exit blend and taper, then the boxes, limiter and warnings.

use super::blend::{blend_curve, min_radius_m};
use super::build::{
    MIN_BLEND_RADIUS_M, Raw, build_body, place_boxes, push, resample, running, taper,
};
use super::place::{beside_track, station_of};
use super::shape::{PitPart, PitShape, PitShapeError, PitWarning};
use super::spec::{PitEnd, PitLaneSpec};
use crate::layout::{Layout, PlanPoint};

/// The pit lane's two blends, as drawn, for the radius check.
struct Blends {
    /// From the entry taper to the body.
    entry: Vec<PlanPoint>,
    /// From the body to the exit taper.
    exit: Vec<PlanPoint>,
}

/// The centreline distance of the merge at `end`.
fn merge_station(
    spec: &PitLaneSpec,
    end: PitEnd,
    ids: &[String],
    track: &Layout,
) -> Result<f64, PitShapeError> {
    let at = &spec.merge(end).at;
    station_of(at, ids, track).ok_or_else(|| PitShapeError::UnknownElement(at.element.clone()))
}

/// The raw points of the whole lane, and its two blends.
fn join(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<(Vec<Raw>, Blends, Layout), PitShapeError> {
    let body = build_body(spec, ids, track)?;
    let (entry_s, exit_s) = (
        merge_station(spec, PitEnd::Entry, ids, track)?,
        merge_station(spec, PitEnd::Exit, ids, track)?,
    );
    let (first, last) = (body.samples[0], body.samples[body.samples.len() - 1]);
    // Entry: along the track edge for the taper, then blend into the body's start.
    let (e, x) = (&spec.entry, &spec.exit);
    let taper_end = beside_track(track, entry_s + e.taper_m, e.at.side, first.half_width);
    let blends = Blends {
        entry: blend_curve(taper_end, first.pose, &e.points),
        exit: blend_curve(
            last.pose,
            beside_track(track, exit_s - x.taper_m, x.at.side, last.half_width),
            &x.points,
        ),
    };
    let mut raw = Vec::new();
    let entry_taper = taper(
        track,
        entry_s,
        entry_s + e.taper_m,
        e.at.side,
        first.half_width,
    );
    push(&mut raw, &entry_taper, first.half_width, PitPart::Entry);
    push(&mut raw, &blends.entry, first.half_width, PitPart::Entry);
    for sample in &body.samples {
        push(
            &mut raw,
            &[(sample.pose.x, sample.pose.y)],
            sample.half_width,
            PitPart::Body,
        );
    }
    // Exit: blend from the body's end to the taper, then along the track edge to the merge.
    push(&mut raw, &blends.exit, last.half_width, PitPart::Exit);
    let exit_taper = taper(
        track,
        exit_s - x.taper_m,
        exit_s,
        x.at.side,
        last.half_width,
    );
    push(&mut raw, &exit_taper, last.half_width, PitPart::Exit);
    Ok((raw, blends, body))
}

/// The warnings that do not need the boxes: crossings and tight blends.
fn shape_warnings(spec: &PitLaneSpec, blends: &Blends) -> Vec<PitWarning> {
    let mut warnings = Vec::new();
    for (end, points) in [(PitEnd::Entry, &blends.entry), (PitEnd::Exit, &blends.exit)] {
        if spec.crosses_track(end) {
            warnings.push(PitWarning::CrossesTrack(end));
        }
        let radius_m = min_radius_m(points);
        if radius_m < MIN_BLEND_RADIUS_M {
            warnings.push(PitWarning::TightBlend { end, radius_m });
        }
    }
    warnings
}

/// Builds `spec` on the main track `track`, whose element ids are `ids`.
///
/// # Errors
/// [`PitShapeError`] when a place names a missing element or the body cannot be built.
pub fn build_pit(
    spec: &PitLaneSpec,
    ids: &[String],
    track: &Layout,
) -> Result<PitShape, PitShapeError> {
    let (raw, blends, body) = join(spec, ids, track)?;
    let (entry_track_s, exit_track_s) = (
        merge_station(spec, PitEnd::Entry, ids, track)?,
        merge_station(spec, PitEnd::Exit, ids, track)?,
    );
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
        warnings: shape_warnings(spec, &blends),
    };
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
mod tests;
