//! The kinds of camera path and of marker along one (STBG-24).

/// Which route a camera path follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// The whole lap on the racing line.
    RacingLine,
    /// The pit lane, entry merge to exit merge.
    PitLane,
    /// A pit stop: the track before the entry, the lane, and the track after the exit.
    PitRun,
}

impl PathKind {
    /// Every kind, in menu order.
    pub const ALL: [Self; 3] = [Self::RacingLine, Self::PitLane, Self::PitRun];

    /// A short stable id for the UI and saved settings.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::RacingLine => "race",
            Self::PitLane => "pit",
            Self::PitRun => "run",
        }
    }

    /// The name the menu shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::RacingLine => "Racing line",
            Self::PitLane => "Pit lane",
            Self::PitRun => "Pit stop run",
        }
    }

    /// The kind with `id`, if any.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }

    /// Whether the path passes through the pit lane.
    #[must_use]
    pub fn has_pit(self) -> bool {
        self != Self::RacingLine
    }
}

/// What a marker on a path marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerKind {
    /// The start and finish line.
    StartFinish,
    /// Where the pit lane leaves the track.
    PitEntry,
    /// Where the pit lane rejoins the track.
    PitExit,
    /// A pit box.
    PitBox,
    /// The start (or end) of the pit speed limit.
    SpeedLimit,
    /// A sector line: where one timing sector ends and the next begins.
    Sector,
    /// The start of a named corner.
    Corner,
}

impl MarkerKind {
    /// A short stable id for the UI.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::StartFinish => "start",
            Self::PitEntry => "pit_entry",
            Self::PitExit => "pit_exit",
            Self::PitBox => "box",
            Self::SpeedLimit => "limit",
            Self::Sector => "sector",
            Self::Corner => "corner",
        }
    }

    /// Every kind of marker.
    pub const ALL: [Self; 7] = [
        Self::StartFinish,
        Self::PitEntry,
        Self::PitExit,
        Self::PitBox,
        Self::SpeedLimit,
        Self::Sector,
        Self::Corner,
    ];

    /// The kind with `id`, if any.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }

    /// Whether the marker belongs to the pit lane (the bar draws these in yellow).
    #[must_use]
    pub fn is_pit(self) -> bool {
        !matches!(self, Self::StartFinish | Self::Sector | Self::Corner)
    }
}

/// A place along a path.
#[derive(Debug, Clone, PartialEq)]
pub struct Marker {
    /// Distance along the path, metres.
    pub s: f64,
    /// What it marks.
    pub kind: MarkerKind,
    /// The short text beside it: a box's number, "Entry", "S1", a corner's name.
    pub label: String,
}
