//! Sampling an elevation file round the track (T-058): every node of a grid over the
//! track's area is taken from the plan to the earth (the plan is a plane touching the
//! earth at the track's place, turned so true north is where the track says), placed on
//! the file's map, and its height read there. Only the part of the file those nodes need
//! is decoded.

use std::io::{Read, Seek};

use super::error::DemError;
use super::geodesy::TangentPlane;
use super::raster::DemFile;
use super::sample::{Values, fill_gaps};
use super::window::PixelWindow;
use crate::ground::{HeightGrid, LAND_SPACING_M, MAX_GRID_NODES};
use crate::layout::PlanPoint;
use crate::sky::GeoPoint;

/// Finest grid spacing kept, metres: the land's own grid (finer detail cannot be drawn).
pub const MIN_IMPORT_SPACING_M: f64 = LAND_SPACING_M;
/// Coarsest grid spacing kept, metres: about a 3 arc-second (90 m) file, plus room.
pub const MAX_IMPORT_SPACING_M: f64 = 200.0;
/// Least share of the grid the file must cover; the rest carries on from its edge.
pub const MIN_COVERED_SHARE: f64 = 0.5;
/// Most height difference the ground round a track may span, metres: more than any
/// real 6 km of the earth (the deepest valley sides are about 3 km), so a larger range is
/// a bad value. It also keeps the grid's 16-bit heights finer than 8 cm.
pub const MAX_IMPORT_RELIEF_M: f64 = 5000.0;
/// Factor the spacing grows by when an area needs more nodes than a grid may hold.
const SPACING_GROWTH: f64 = 1.25;
/// Values read past the outermost node on each side, for the spline's neighbours.
const WINDOW_PAD: f64 = 2.0;

/// Where the track is and what area to cover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImportSpec {
    /// The track's place: the plan's origin on the earth.
    pub place: GeoPoint,
    /// How far true north is turned clockwise from the plan's north, degrees.
    pub north_deg: f64,
    /// The plan area to cover: south-west and north-east corners (east, north), metres.
    pub area: (PlanPoint, PlanPoint),
}

/// Heights sampled from a file, in the file's own metres above its sea level.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedHeights {
    /// The grid over the area.
    pub grid: HeightGrid,
    /// Share of the grid's nodes the file covered.
    pub covered: f64,
    /// The file's own pixel size at the track, metres.
    pub file_spacing_m: f64,
}

/// Plan point `p` (east, north on the plan) as true east and north, with true north
/// `north_deg` clockwise of the plan's north.
#[must_use]
pub fn plan_to_true(p: PlanPoint, north_deg: f64) -> PlanPoint {
    // True north lies along (sin, cos) on the plan; east is a quarter turn clockwise of it.
    let (s, c) = north_deg.to_radians().sin_cos();
    (p.0 * c - p.1 * s, p.0 * s + p.1 * c)
}

/// The grid over `area` at `spacing_m` or coarser, so it has at most
/// [`MAX_GRID_NODES`] nodes: its spacing, columns and rows.
///
/// # Errors
/// [`DemError::TooLarge`] when even the coarsest spacing needs too many nodes, or the
/// area or spacing is not a finite size.
pub fn grid_size(
    area: (PlanPoint, PlanPoint),
    spacing_m: f64,
) -> Result<(f64, usize, usize), DemError> {
    // Step 1: refuse sizes that are not numbers before any arithmetic on them.
    let (w, h) = (area.1.0 - area.0.0, area.1.1 - area.0.1);
    if !(w.is_finite() && h.is_finite() && spacing_m.is_finite() && spacing_m > 0.0) {
        return Err(DemError::TooLarge(
            "the track's area or the file's pixel size is not a usable number".to_owned(),
        ));
    }
    // Step 2: grow the spacing until the node count fits, counting in floats so a huge
    // area cannot overflow.
    let (w, h) = (w.max(0.0), h.max(0.0));
    let mut spacing = spacing_m.clamp(MIN_IMPORT_SPACING_M, MAX_IMPORT_SPACING_M);
    loop {
        let (cols, rows) = ((w / spacing).ceil() + 1.0, (h / spacing).ceil() + 1.0);
        if cols * rows <= MAX_GRID_NODES as f64 {
            return Ok((spacing, (cols as usize).max(2), (rows as usize).max(2)));
        }
        spacing *= SPACING_GROWTH;
        if spacing > MAX_IMPORT_SPACING_M {
            return Err(DemError::TooLarge(
                "the track's area is too large to cover".to_owned(),
            ));
        }
    }
}

/// Refuses heights spanning more than [`MAX_IMPORT_RELIEF_M`].
///
/// # Errors
/// [`DemError::Implausible`] naming the range, when it is too large.
pub fn check_relief(heights: &[f32]) -> Result<(), DemError> {
    // The range of the finite heights.
    let (low, high) = heights
        .iter()
        .filter(|h| h.is_finite())
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &h| {
            (lo.min(f64::from(h)), hi.max(f64::from(h)))
        });
    if high - low <= MAX_IMPORT_RELIEF_M {
        return Ok(());
    }
    Err(DemError::Implausible(format!(
        "they span {:.0} m round the track, more than {MAX_IMPORT_RELIEF_M:.0} m",
        high - low
    )))
}

/// The pixel window holding every value index in `indexes` plus the spline's
/// neighbours, clipped to a `width` by `height` image; None when it misses the image.
#[must_use]
pub fn window_of(indexes: &[(f64, f64)], width: u32, height: u32) -> Option<PixelWindow> {
    // The indexes' box, padded, then clipped.
    let fold = |f: fn(f64, f64) -> f64, start: f64, pick: fn(&(f64, f64)) -> f64| {
        indexes.iter().map(pick).fold(start, f)
    };
    let c0 = (fold(f64::min, f64::INFINITY, |p| p.0) - WINDOW_PAD)
        .floor()
        .max(0.0);
    let r0 = (fold(f64::min, f64::INFINITY, |p| p.1) - WINDOW_PAD)
        .floor()
        .max(0.0);
    let c1 = (fold(f64::max, f64::NEG_INFINITY, |p| p.0) + WINDOW_PAD)
        .ceil()
        .min(f64::from(width) - 1.0);
    let r1 = (fold(f64::max, f64::NEG_INFINITY, |p| p.1) + WINDOW_PAD)
        .ceil()
        .min(f64::from(height) - 1.0);
    (c0 <= c1 && r0 <= r1).then(|| PixelWindow {
        col0: c0 as u32,
        row0: r0 as u32,
        cols: (c1 - c0) as u32 + 1,
        rows: (r1 - r0) as u32 + 1,
    })
}

/// The file's pixel size at the plan's origin, metres: the smaller of its width and
/// height there, from how fast the value index changes along the plan.
#[must_use]
pub fn file_spacing_m(to_index: &dyn Fn(PlanPoint) -> (f64, f64)) -> f64 {
    // One metre east and north of the origin.
    let (o, e, n) = (
        to_index((0.0, 0.0)),
        to_index((1.0, 0.0)),
        to_index((0.0, 1.0)),
    );
    let per_m_col = (e.0 - o.0).hypot(n.0 - o.0);
    let per_m_row = (e.1 - o.1).hypot(n.1 - o.1);
    (1.0 / per_m_col).min(1.0 / per_m_row)
}

/// Reads the heights of the elevation file in `reader` over `spec`'s area.
///
/// # Errors
/// A [`DemError`] for an unreadable or unsupported file, one that misses the track or
/// covers less than [`MIN_COVERED_SHARE`] of the area, one too large to read, or one
/// whose heights span more than [`MAX_IMPORT_RELIEF_M`].
pub fn import_heights<R: Read + Seek>(
    reader: R,
    spec: &ImportSpec,
) -> Result<ImportedHeights, DemError> {
    // Step 1: open the file and set up the plan-to-file mapping.
    spec.place.check().map_err(|_| DemError::NoPlace)?;
    let mut dem = DemFile::open(reader)?;
    let (plane, crs, georef) = (TangentPlane::new(spec.place), dem.keys.crs, dem.georef);
    let to_index = |p: PlanPoint| {
        let (east, north) = plan_to_true(p, spec.north_deg);
        let (x, y) = crs.project(plane.to_geo(east, north));
        georef.value_index(x, y)
    };
    // Step 2: the grid's nodes on the file, and the part of the file they need.
    let file_spacing = file_spacing_m(&to_index);
    let (spacing, cols, rows) = grid_size(spec.area, file_spacing)?;
    let origin = spec.area.0;
    let indexes: Vec<(f64, f64)> = (0..rows)
        .flat_map(|r| (0..cols).map(move |c| (c, r)))
        .map(|(c, r)| to_index((origin.0 + c as f64 * spacing, origin.1 + r as f64 * spacing)))
        .collect();
    let window = window_of(&indexes, dem.width, dem.height).ok_or(DemError::Outside)?;
    let read = dem.read_window(window)?;
    // Step 3: each node's height, then the gaps filled from their neighbours.
    let values = Values {
        heights: &read,
        cols: window.cols as usize,
        rows: window.rows as usize,
    };
    let (dc, dr) = (f64::from(window.col0), f64::from(window.row0));
    let mut heights: Vec<f32> = indexes
        .iter()
        .map(|&(c, r)| values.sample(c - dc, r - dr))
        .collect();
    let covered = heights.iter().filter(|h| h.is_finite()).count() as f64 / heights.len() as f64;
    if covered == 0.0 {
        return Err(DemError::Outside);
    }
    if covered < MIN_COVERED_SHARE {
        return Err(DemError::TooSparse);
    }
    check_relief(&heights)?;
    fill_gaps(&mut heights, cols);
    Ok(ImportedHeights {
        grid: HeightGrid::from_heights(origin, spacing, (cols, rows), &heights),
        covered,
        file_spacing_m: file_spacing,
    })
}

#[cfg(test)]
mod tests;
