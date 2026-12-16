//! The built-in checks, one module each.
//!
//! Each check owns the files it reports on; checks that depend on another
//! check's file skip quietly when it cannot be read, so a problem is reported once.

mod ai_lines;
mod data_files;
mod external;
mod ground_gaps;
mod kn5;
mod markers;
mod materials;
mod road_shape;
mod spawn_height;
mod structure;
mod surfaces;
mod textures;
mod time_attack;
mod vertex_limit;

pub use ai_lines::AiLines;
pub use data_files::{DataFiles, MAP_SECTION, UI_LENGTH, UI_PITBOXES, json_number};
pub use external::External;
pub use ground_gaps::{GAP_TOLERANCE_M, GroundGaps, MAX_STEP_M};
pub use kn5::Kn5Read;
pub use markers::{AB_GATES, Markers, REQUIRED as REQUIRED_MARKERS, REQUIRED_POINT_TO_POINT};
pub use materials::Materials;
pub use road_shape::{
    MAX_GRADE, MAX_TWIST_PER_M, MIN_CLEARANCE_M, MIN_CREST_RADIUS_M, RoadShape, SAME_LEVEL_M,
};
pub use spawn_height::{
    BURIED_REACH_M, MAX_SPAWN_CLEARANCE_M, SPAWN_TOLERANCE_M, SpawnHeight, Stand, is_spawn, stand,
};
pub use structure::{RECOMMENDED, REQUIRED, Structure};
pub use surfaces::{BUILTIN_KEYS, Surfaces};
pub use textures::Textures;
pub use time_attack::{SUSPECTS, TimeAttack};
pub use vertex_limit::VertexLimit;

use stb_core::kn5::Kn5;

use crate::check::Check;
use crate::track::TrackFolder;

/// Each model that parsed, with its file name. Models that failed are the kn5 check's to report.
pub(crate) fn parsed_kn5s(track: &TrackFolder) -> impl Iterator<Item = (&str, &Kn5)> {
    track
        .kn5s()
        .iter()
        .filter_map(|m| m.kn5.as_ref().ok().map(|k| (m.file.as_str(), k)))
}

/// The dummy that marks a point-to-point (A-to-B) track's start gate (T-071).
pub const AB_START_MARKER: &str = "AC_AB_START_L";

/// Whether the track is point-to-point: a parsed model has the A-to-B start gate. Such
/// a track is timed from start to finish gate, so its AI line is open and it has no lap
/// gate (T-071).
pub(crate) fn is_point_to_point(track: &TrackFolder) -> bool {
    parsed_kn5s(track).any(|(_, k)| k.root.walk().iter().any(|n| n.name == AB_START_MARKER))
}

/// Every built-in check, cheapest first, so a broken layout is reported before heavy parsing.
#[must_use]
pub fn builtin() -> Vec<Box<dyn Check>> {
    vec![
        Box::new(Structure),
        Box::new(DataFiles),
        Box::new(Kn5Read),
        Box::new(VertexLimit),
        Box::new(Textures),
        Box::new(Materials),
        Box::new(Surfaces),
        Box::new(AiLines),
        Box::new(Markers),
        Box::new(SpawnHeight),
        Box::new(RoadShape),
        Box::new(GroundGaps),
        Box::new(TimeAttack),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_ids_are_unique() {
        // Ids select checks and label reports, so they must not clash.
        let checks = builtin();
        let ids: Vec<_> = checks.iter().map(|c| c.id()).collect();
        let mut unique = ids.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(ids.len(), unique.len());
        assert!(builtin().iter().all(|c| !c.description().is_empty()));
    }

    #[test]
    fn point_to_point_tracks_are_told_by_their_start_gate() {
        use crate::testing::Fixture;
        assert!(!is_point_to_point(&Fixture::oval("oval").track()));
        assert!(is_point_to_point(&Fixture::hillclimb("hillclimb").track()));
    }
}
