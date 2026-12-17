//! Problems the editor can see before an export (T-256, T-258): a kerb that runs
//! backwards, an area whose ends are too close, a wall that does not fit, a sector
//! shorter than a timing gate allows. Each is listed with where on the lap it lies,
//! so the UI can flag it live and centre the map on it, and an export refusal can
//! name the same place.

use super::state::Editor;
use crate::ground::AreaError;
use crate::kerb::KerbBands;
use crate::layout::{Station, station_s};
use crate::timing::MIN_GATE_GAP_M;

/// The id of the open-road problem: the road is one thing, so it needs no real id.
pub const OPEN_ROAD_ID: &str = "road";

/// Which kind of thing a [`Problem`] is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProblemKind {
    /// A kerb that does not fit the layout.
    Kerb,
    /// A drivable area that cannot be built.
    Area,
    /// A wall that does not fit the layout.
    Wall,
    /// A sector shorter than the timing gates allow.
    Sector,
    /// The point-to-point road itself, such as one with a pit lane (T-257).
    OpenRoad,
}

impl ProblemKind {
    /// The kind's name as the UI uses it (`kerb`, `area`, `wall`, `sector`).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Kerb => "kerb",
            Self::Area => "area",
            Self::Wall => "wall",
            Self::Sector => "sector",
            Self::OpenRoad => "road",
        }
    }
}

/// One thing that would stop an export, and where it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// What the problem is about.
    pub kind: ProblemKind,
    /// The id of the kerb, area, wall or sector line concerned.
    pub id: String,
    /// What is wrong, as one line, with no place in it.
    pub message: String,
    /// Plan distance round the lap where it lies; `None` when its station is gone.
    pub lap_m: Option<f64>,
    /// The plan point (x east, y south) at `lap_m`, for the map to centre on.
    pub at: Option<[f64; 2]>,
}

impl Problem {
    /// The message with the place appended, as shown in the list and in export errors.
    #[must_use]
    pub fn located_message(&self) -> String {
        match self.lap_m {
            Some(s) => format!("{} (about {s:.0} m round the lap)", self.message),
            None => self.message.clone(),
        }
    }
}

impl Editor {
    /// Every problem in the document that would fail an export, in the order kerbs,
    /// areas, walls, sectors, then the open road. Empty when the document is clean.
    #[must_use]
    pub fn export_problems(&self) -> Vec<Problem> {
        // Each kind on its own, then joined in a fixed order.
        let mut problems = self.kerb_problems();
        problems.extend(self.area_problems());
        problems.extend(self.wall_problems());
        problems.extend(self.sector_problems());
        problems.extend(self.open_road_problem());
        problems
    }

    /// A problem of `kind` with `id`, placed at `station` when that is on the layout.
    fn problem(&self, kind: ProblemKind, id: &str, message: String, station: &Station) -> Problem {
        let lap_m = station_s(station, self.document().ids(), self.layout());
        self.problem_at(kind, id, message, lap_m)
    }

    /// A problem of `kind` with `id`, placed at plan distance `lap_m` when known.
    fn problem_at(
        &self,
        kind: ProblemKind,
        id: &str,
        message: String,
        lap_m: Option<f64>,
    ) -> Problem {
        // The map point comes from the layout, so the UI needs no geometry of its own.
        let at = lap_m.map(|s| {
            let (x, y) = self.layout().point_at(s);
            [x, y]
        });
        Problem {
            kind,
            id: id.to_owned(),
            message,
            lap_m,
            at,
        }
    }

    /// Kerbs that are off the layout or run backwards, each checked on its own.
    fn kerb_problems(&self) -> Vec<Problem> {
        let doc = self.document();
        doc.kerbs()
            .iter()
            .filter_map(|k| {
                // Resolve alone so one bad kerb does not hide the next.
                let err =
                    KerbBands::resolve(std::slice::from_ref(k), doc.ids(), self.layout()).err()?;
                Some(self.problem(ProblemKind::Kerb, &k.id, err.to_string(), &k.start))
            })
            .collect()
    }

    /// Areas that cannot be built. An area whose outline needs road heights that
    /// cannot be made is not listed: that is a layout problem, not the area's.
    fn area_problems(&self) -> Vec<Problem> {
        let Ok(outlines) = self.runoff_outlines() else {
            return Vec::new();
        };
        self.document()
            .runoff_areas()
            .iter()
            .zip(outlines)
            .filter_map(|(a, result)| {
                let err: AreaError = result.err()?;
                let message = format!("area {}: {err}", a.name);
                Some(self.problem(ProblemKind::Area, &a.id, message, &a.start))
            })
            .collect()
    }

    /// Walls that do not fit the layout.
    fn wall_problems(&self) -> Vec<Problem> {
        let spans = self.wall_spans();
        spans
            .into_iter()
            .filter_map(|(w, result)| {
                let err = result.err()?;
                let message = format!("wall {}: {err}", w.id);
                Some(self.problem(ProblemKind::Wall, &w.id, message, &w.start))
            })
            .collect()
    }

    /// The reason a point-to-point track cannot export (a pit lane on it, ends that
    /// meet), placed at the road's start. None for a circuit or a track that can.
    fn open_road_problem(&self) -> Option<Problem> {
        let reason = self.point_to_point_refusal()?;
        Some(self.problem_at(
            ProblemKind::OpenRoad,
            OPEN_ROAD_ID,
            reason.to_owned(),
            Some(0.0),
        ))
    }

    /// Sector lines that close a sector shorter than [`MIN_GATE_GAP_M`], counting from
    /// the timing line round the lap. A track timed automatically has none.
    fn sector_problems(&self) -> Vec<Problem> {
        // Lines in driving order from the timing line, as AC numbers its gates.
        let lap_m = self.layout().length_m;
        let mut lines: Vec<(f64, String, f64)> = self
            .sector_line_places()
            .into_iter()
            .map(|(id, s)| (self.distance_from_timing(s), id, s))
            .collect();
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Each sector runs from the previous gate (the timing line first) to this line;
        // the last runs on to the timing line again, so it is blamed on the last line.
        let mut problems = Vec::new();
        let mut previous = 0.0;
        for (i, (d, id, s)) in lines.iter().enumerate() {
            let closing = if i + 1 == lines.len() {
                lap_m - d
            } else {
                f64::INFINITY
            };
            let gap = (d - previous).min(closing);
            if gap < MIN_GATE_GAP_M {
                let message = format!(
                    "sector line {id} leaves a sector only {gap:.1} m long; keep sector lines at least {MIN_GATE_GAP_M:.0} m apart"
                );
                problems.push(self.problem_at(ProblemKind::Sector, id, message, Some(*s)));
            }
            previous = *d;
        }
        problems
    }
}

#[cfg(test)]
mod tests;
