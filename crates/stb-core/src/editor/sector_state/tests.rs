//! Unit tests for the parent module.
use super::*;
use crate::editor::{Document, FileMeta};
use crate::kn5::{NodeKind, read_kn5};
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

/// Plan distance of `at` on the editor's layout.
fn s_of(ed: &Editor, at: &Station) -> f64 {
    lap_s(at, ed.document().ids(), ed.layout()).unwrap()
}

#[test]
fn automatic_timing_splits_any_lap_in_thirds() {
    let ed = editor();
    assert!(ed.sector_line_places().is_empty());
    assert_eq!(
        ed.sector_fractions(0.0),
        AUTOMATIC_SECTOR_FRACTIONS.to_vec()
    );
    assert_eq!(
        ed.sector_fractions(123.0),
        AUTOMATIC_SECTOR_FRACTIONS.to_vec()
    );
}

#[test]
fn placed_lines_report_their_place_and_share_of_the_lap() {
    let mut ed = editor();
    let at = Station::new("e3", 0.5);
    let id = ed.add_sector_line(at.clone(), 1_000).unwrap();
    let s = s_of(&ed, &at);
    assert_eq!(ed.sector_line_places(), vec![(id, s)]);
    let lap = ed.layout().length_m;
    assert!((ed.sector_fractions(0.0)[0] - s / lap).abs() < 1e-12);
    // Measured from a start line past it, it wraps round the lap.
    let wrapped = ed.sector_fractions(s + 10.0)[0];
    assert!((wrapped - (lap - 10.0) / lap).abs() < 1e-12);
}

#[test]
fn each_edit_is_an_undo_step_and_a_drag_is_one() {
    let mut ed = editor();
    let id = ed.add_sector_line(Station::new("e1", 0.5), 1_000).unwrap();
    // Two moves in one drag merge into one step.
    ed.move_sector_line(&id, Station::new("e1", 0.6), 3_000)
        .unwrap();
    ed.move_sector_line(&id, Station::new("e1", 0.7), 3_010)
        .unwrap();
    ed.remove_sector_line(&id, 6_000).unwrap();
    assert_eq!(ed.document().sector_lines(), Some(&[][..]));
    assert!(ed.undo());
    assert_eq!(
        ed.document().sector_lines().unwrap()[0].at,
        Station::new("e1", 0.7)
    );
    assert!(ed.undo());
    assert_eq!(
        ed.document().sector_lines().unwrap()[0].at,
        Station::new("e1", 0.5)
    );
    assert!(ed.undo());
    assert_eq!(ed.document().sector_lines(), None);
    // Only the step that opened the track is left; refused edits record nothing.
    assert!(ed.remove_sector_line("s9", 9_000).is_err());
    assert!(ed.undo() && !ed.can_undo());
}

#[test]
fn back_to_automatic_is_one_step_and_only_when_needed() {
    let mut ed = editor();
    // Already automatic: only the step that opened the track is there to undo.
    ed.use_automatic_sectors(500).unwrap();
    assert!(ed.undo() && !ed.can_undo());
    ed.add_sector_line(Station::new("e1", 0.5), 1_000).unwrap();
    ed.use_automatic_sectors(5_000).unwrap();
    assert_eq!(ed.document().sector_lines(), None);
    assert!(ed.undo());
    assert_eq!(ed.document().sector_lines().unwrap().len(), 1);
}

/// The `AC_TIME` dummies in a built export: name and plan position `(x, -z)`.
fn gates(ed: &Editor) -> Vec<(String, f64, f64)> {
    let mut spec = ExportSpec::new("timing");
    spec.texture_side = 16;
    let built = ed.build_export(&spec).unwrap();
    let kn5 = built
        .files
        .files
        .iter()
        .find(|f| f.path == "timing.kn5")
        .unwrap();
    read_kn5(&kn5.bytes)
        .unwrap()
        .root
        .walk()
        .iter()
        .filter(|n| n.name.starts_with("AC_TIME"))
        .filter_map(|n| match n.kind {
            NodeKind::Dummy { matrix } => Some((
                n.name.clone(),
                f64::from(matrix[12]),
                -f64::from(matrix[14]),
            )),
            NodeKind::Mesh(_) => None,
        })
        .collect()
}

#[test]
fn export_puts_one_gate_pair_at_each_placed_line() {
    let mut ed = editor();
    assert_eq!(gates(&ed).len(), 6);
    let at = Station::new("e3", 0.5);
    ed.add_sector_line(at.clone(), 1_000).unwrap();
    let found = gates(&ed);
    let names: Vec<_> = found.iter().map(|g| g.0.as_str()).collect();
    assert_eq!(
        names,
        ["AC_TIME_0_L", "AC_TIME_0_R", "AC_TIME_1_L", "AC_TIME_1_R"]
    );
    // The pair straddles the line: their midpoint is on the centreline there.
    let (x, y) = (
        f64::midpoint(found[2].1, found[3].1),
        f64::midpoint(found[2].2, found[3].2),
    );
    let (s, offset) = ed.layout().position_of(x, y, None);
    assert!((s - s_of(&ed, &at)).abs() < 0.5, "{s}");
    assert!(offset.abs() < 0.5, "{offset}");
}

#[test]
fn a_lap_with_no_lines_exports_only_the_start_gate() {
    let mut ed = editor();
    let id = ed.add_sector_line(Station::new("e3", 0.5), 1_000).unwrap();
    ed.remove_sector_line(&id, 2_000).unwrap();
    assert_eq!(gates(&ed).len(), 2);
}

#[test]
fn a_separate_timing_line_is_where_the_sectors_count_from() {
    let mut ed = editor();
    let lap = ed.layout().length_m;
    let id = ed.add_sector_line(Station::new("e3", 0.5), 1_000).unwrap();
    let s = s_of(&ed, &Station::new("e3", 0.5));
    // With one line, the sector counts from the start line...
    let from_start = ed.sector_fractions(ed.timing_origin_s())[0];
    // ...and with a timing line 40 m before the sector, it is 40 m from it.
    let timing = Station::new("e3", 0.5 - 40.0 / ed.layout().element_length_m(2));
    ed.set_timing_line(timing, 2_000).unwrap();
    let fractions = ed.sector_fractions(ed.timing_origin_s());
    assert!((fractions[0] - 40.0 / lap).abs() < 1e-9, "{fractions:?}");
    assert_ne!(from_start.to_bits(), fractions[0].to_bits());
    assert_eq!(ed.sector_line_places()[0], (id, s));
}

#[test]
fn export_puts_gate_zero_on_the_separate_timing_line_and_the_sector_after_it() {
    let mut ed = editor();
    let (timing, sector) = (Station::new("e3", 0.3), Station::new("e3", 0.7));
    ed.set_timing_line(timing.clone(), 1_000).unwrap();
    ed.add_sector_line(sector.clone(), 2_000).unwrap();
    let found = gates(&ed);
    assert_eq!(found.len(), 4);
    // Each pair straddles its line, so the midpoint is on the centreline there.
    for (pair, at) in [(0, &timing), (2, &sector)] {
        let (x, y) = (
            f64::midpoint(found[pair].1, found[pair + 1].1),
            f64::midpoint(found[pair].2, found[pair + 1].2),
        );
        let (s, offset) = ed.layout().position_of(x, y, None);
        assert!((s - s_of(&ed, at)).abs() < 0.5, "gate {pair}: {s}");
        assert!(offset.abs() < 0.5, "{offset}");
    }
}

#[test]
fn add_automatic_sectors_places_two_lines_at_thirds_from_the_timing_line() {
    let mut ed = editor();
    ed.add_automatic_sectors(1_000).unwrap();
    let lap = ed.layout().length_m;
    let from_timing: Vec<f64> = ed
        .sector_line_places()
        .iter()
        .map(|(_, s)| ed.distance_from_timing(*s) / lap)
        .collect();
    assert_eq!(from_timing.len(), 2);
    assert!((from_timing[0] - 1.0 / 3.0).abs() < 1e-6, "{from_timing:?}");
    assert!((from_timing[1] - 2.0 / 3.0).abs() < 1e-6, "{from_timing:?}");
    // They export in the same places as the automatic timing did.
    assert_eq!(gates(&ed).len(), 6);
    // One undo step puts the track back on automatic timing.
    assert!(ed.undo());
    assert_eq!(ed.document().sector_lines(), None);
}

#[test]
fn add_automatic_sectors_follows_a_separate_timing_line() {
    let mut ed = editor();
    ed.set_timing_line(Station::new("e3", 0.5), 500).unwrap();
    ed.add_automatic_sectors(1_000).unwrap();
    let lap = ed.layout().length_m;
    let first = ed.sector_line_places()[0].1;
    assert!((ed.distance_from_timing(first) - lap / 3.0).abs() < 1e-6);
    // Doing it again replaces the lines instead of adding to them.
    ed.add_automatic_sectors(3_000).unwrap();
    assert_eq!(ed.sector_line_places().len(), 2);
}
