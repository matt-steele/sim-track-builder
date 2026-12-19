//! Camera paths (STBG-24): a named route the preview camera rides, as a polyline of road
//! surface points with the surface's up, plus markers (start line, pit entry, boxes ...).
//! The camera is always "at distance `s` along path P". A path owns its samples, so it needs
//! neither the editor nor the `.stbg` format: the editor builds paths from its road and pit
//! lane, and a player can build them from stored samples. World metres, Y up.

mod kind;

use crate::math::Vec3;
pub use kind::{Marker, MarkerKind, PathKind};

/// Height of the driver's eyes above the road surface, metres: a low race-car seat.
pub const DRIVER_EYE_HEIGHT_M: f64 = 0.95;
/// Half the span of path the heading is measured over, metres: long enough to smooth the
/// sample spacing, short enough to turn with each corner.
pub const HEADING_SPAN_M: f64 = 3.0;
/// Spacing of a path's samples, metres: fine enough for crests and corners.
pub const PATH_STEP_M: f64 = 1.0;

/// Where the driver's eyes are and how they are oriented.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DrivePose {
    /// The eyes' position, world metres.
    pub eye: Vec3,
    /// Unit direction of travel, including the road's climb.
    pub forward: Vec3,
    /// Unit vector up from the road surface (leaning with banking and camber).
    pub up: Vec3,
}

/// One point of a path: the road surface and its up, `s` metres from the path's start.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PathSample {
    /// Distance along the path, metres.
    pub s: f64,
    /// The road surface point, world metres.
    pub surface: Vec3,
    /// Unit vector up from the surface there.
    pub up: Vec3,
}

/// A route for the camera: samples in increasing `s`, from 0 to the path's length.
#[derive(Debug, Clone, PartialEq)]
pub struct CameraPath {
    /// Which route this is.
    kind: PathKind,
    /// Whether the path is a loop: distances wrap rather than stopping at the ends.
    closed: bool,
    /// The samples, at least two, first at 0.
    samples: Vec<PathSample>,
    /// The places worth jumping to or showing on a scrub bar, in increasing `s`.
    markers: Vec<Marker>,
}

impl CameraPath {
    /// A path of `kind` through `samples` (distances measured from the first), with its
    /// `markers`. `None` for fewer than two samples or no length to travel.
    #[must_use]
    pub fn new(
        kind: PathKind,
        closed: bool,
        samples: Vec<PathSample>,
        mut markers: Vec<Marker>,
    ) -> Option<Self> {
        // Step 1: a path needs somewhere to go.
        let length = samples.last()?.s - samples.first()?.s;
        if samples.len() < 2 || length <= 0.0 {
            return None;
        }
        // Step 2: count distance from the first sample, and keep the markers in order.
        let base = samples[0].s;
        let samples = samples
            .into_iter()
            .map(|p| PathSample { s: p.s - base, ..p })
            .collect();
        markers.sort_by(|a, b| a.s.total_cmp(&b.s));
        Some(Self {
            kind,
            closed,
            samples,
            markers,
        })
    }

    /// Which route this is.
    #[must_use]
    pub fn kind(&self) -> PathKind {
        self.kind
    }

    /// Whether distances wrap past the end.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// The path's length, metres.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.samples.last().map_or(0.0, |p| p.s)
    }

    /// The path's markers, in order of distance.
    #[must_use]
    pub fn markers(&self) -> &[Marker] {
        &self.markers
    }

    /// `s` brought onto the path: a loop wraps, an open path holds its ends.
    fn held(&self, s: f64) -> f64 {
        let length = self.length_m();
        if self.closed {
            s.rem_euclid(length)
        } else {
            s.clamp(0.0, length)
        }
    }

    /// The road surface point and its up `s` metres along, blended between the two samples
    /// either side.
    #[must_use]
    pub fn surface_at(&self, s: f64) -> (Vec3, Vec3) {
        // Step 1: the samples either side of `s`.
        let s = self.held(s);
        let last = self.samples.len() - 1;
        let after = self.samples.partition_point(|p| p.s <= s).clamp(1, last);
        let (a, b) = (&self.samples[after - 1], &self.samples[after]);
        // Step 2: blend them.
        let t = if b.s > a.s {
            ((s - a.s) / (b.s - a.s)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (
            a.surface.lerp(b.surface, t),
            a.up.lerp(b.up, t).normalized(),
        )
    }

    /// The eye pose `s` metres along the path, `eye_height_m` above the road, looking along
    /// the path (measured over a short span either side, so it climbs with the road).
    #[must_use]
    pub fn pose(&self, s: f64, eye_height_m: f64) -> DrivePose {
        // Step 1: the point on the road and its up.
        let (surface, up) = self.surface_at(s);
        // Step 2: face along the path.
        let behind = self.surface_at(s - HEADING_SPAN_M).0;
        let ahead = self.surface_at(s + HEADING_SPAN_M).0;
        // Step 3: lift the eyes off the surface along its up.
        DrivePose {
            eye: surface + up * eye_height_m,
            forward: (ahead - behind).normalized(),
            up,
        }
    }

    /// The distance of the nearest marker of `kind` strictly beyond `from` (`forward`) or
    /// strictly before it, if any. Used to jump from box to box.
    #[must_use]
    pub fn next_marker(&self, from: f64, forward: bool, kind: MarkerKind) -> Option<f64> {
        // Step 1: the markers of the kind, in order.
        let mut of_kind = self.markers.iter().filter(|m| m.kind == kind).map(|m| m.s);
        // Step 2: the first beyond, or the last before.
        if forward {
            of_kind.find(|s| *s > from + MARKER_EPSILON_M)
        } else {
            of_kind.rfind(|s| *s < from - MARKER_EPSILON_M)
        }
    }

    /// The stretch from `from` to `to` metres along, as a new path of `kind` with no markers.
    /// A loop may run past its ends; an open path holds them. `None` for an empty stretch.
    #[must_use]
    pub fn stretch(&self, kind: PathKind, from: f64, to: f64) -> Option<Self> {
        // Step 1: hold an open path's ends; a loop keeps the asked range and wraps while sampling.
        let (from, to) = if self.closed {
            (from, to)
        } else {
            (self.held(from), self.held(to))
        };
        // Step 2: resample evenly, about one sample per step.
        let count = ((to - from) / PATH_STEP_M).ceil();
        if count < 1.0 {
            return None;
        }
        let count = count as usize;
        let samples = (0..=count)
            .map(|i| {
                let along = (to - from) * i as f64 / count as f64;
                let (surface, up) = self.surface_at(from + along);
                PathSample {
                    s: along,
                    surface,
                    up,
                }
            })
            .collect();
        Self::new(kind, false, samples, Vec::new())
    }

    /// `parts` joined end to end into one open path of `kind`; each part's markers keep their
    /// place in it. `None` when no part has length.
    #[must_use]
    pub fn chain(kind: PathKind, parts: &[Self]) -> Option<Self> {
        let (mut samples, mut markers): (Vec<PathSample>, Vec<Marker>) = (Vec::new(), Vec::new());
        let mut offset = 0.0;
        // Each part starts where the last ended; its first sample repeats that join, so it is dropped.
        for part in parts {
            let skip = usize::from(!samples.is_empty());
            samples.extend(part.samples.iter().skip(skip).map(|p| PathSample {
                s: p.s + offset,
                ..*p
            }));
            markers.extend(part.markers.iter().map(|m| Marker {
                s: m.s + offset,
                ..m.clone()
            }));
            offset += part.length_m();
        }
        Self::new(kind, false, samples, markers)
    }
}

/// How far a marker must be from the camera to count as another place, metres.
pub const MARKER_EPSILON_M: f64 = 0.5;

#[cfg(test)]
mod tests;
