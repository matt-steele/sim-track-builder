//! Unit tests for the parent module.
use super::*;
use crate::editor::{FileMeta, open_file};
use crate::grid::RowStyle;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};

/// An editor holding the stadium, opened at time 0.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor
}

#[test]
fn a_new_document_has_the_default_design() {
    let ed = editor();
    assert_eq!(ed.document().grid(), &GridDesign::default());
    assert_eq!(ed.document().wanted_markers().grid_slots, 12);
    assert_eq!(ed.document().wanted_markers().pit_boxes, 12);
}

#[test]
fn settings_change_by_save_name_and_counts_take_slider_floats() {
    let mut doc = Document::default();
    doc.set_grid_setting("slots", json!(8.0)).unwrap();
    doc.set_grid_setting("rowStyle", json!("sideBySide"))
        .unwrap();
    doc.set_grid_setting("poleSide", json!("right")).unwrap();
    doc.set_grid_setting("rowGapM", json!(10.5)).unwrap();
    let grid = doc.grid();
    assert_eq!(grid.slots, 8);
    assert_eq!(grid.shape.row_style, RowStyle::SideBySide);
    assert_eq!(grid.shape.pole_side, Side::Right);
    assert_eq!(grid.shape.row_gap_m, 10.5);
}

#[test]
fn bad_settings_are_refused_and_change_nothing() {
    let mut doc = Document::default();
    for (name, value) in [
        ("hedges", json!(1)),
        ("slots", json!(0)),
        ("slots", json!(2.5)),
        ("columns", json!(4)),
        ("rowGapM", json!(1.0)),
        ("poleSide", json!("middle")),
        ("pitFirstM", json!("far")),
    ] {
        assert!(
            doc.set_grid_setting(name, value.clone()).is_err(),
            "{name} = {value}"
        );
    }
    assert_eq!(doc.grid(), &GridDesign::default());
    // A whole design is checked too.
    let bad = GridDesign {
        boxes: 0,
        ..GridDesign::default()
    };
    assert!(doc.set_grid(bad).is_err());
    let good = GridDesign {
        boxes: 3,
        ..GridDesign::default()
    };
    doc.set_grid(good).unwrap();
    assert_eq!(doc.grid().boxes, 3);
}

#[test]
fn a_slider_drag_is_one_undo_step_and_the_layout_holds_still() {
    let mut ed = editor();
    let samples = ed.layout().samples.clone();
    for (k, gap) in [9.0, 10.0, 11.0].into_iter().enumerate() {
        ed.set_grid_setting("rowGapM", json!(gap), 1_000 + k as u64 * 50)
            .unwrap();
    }
    ed.set_grid_setting("slots", json!(4), 10_000).unwrap();
    assert_eq!(ed.layout().samples, samples);
    assert!(ed.undo());
    assert_eq!(ed.document().grid().slots, 12);
    assert_eq!(ed.document().grid().shape.row_gap_m, 11.0);
    assert!(ed.undo());
    assert_eq!(ed.document().grid(), &GridDesign::default());
    assert!(ed.set_grid_setting("slots", json!(99), 20_000).is_err());
}

#[test]
fn saves_only_a_changed_design_and_reads_it_back() {
    let mut doc = Document::default();
    let plain = doc.to_file_text("t", "now");
    assert!(!plain.contains(&format!("\"{GRID_FIELD}\"")));
    doc.set_grid_setting("columns", json!(3)).unwrap();
    doc.set_grid_setting("pitSide", json!("left")).unwrap();
    let text = doc.to_file_text("t", "now");
    let back = open_file(&text).unwrap();
    assert_eq!(back.grid(), doc.grid());
    assert!(back.meta().scenario_extras.get(GRID_FIELD).is_none());
}

#[test]
fn an_unreadable_or_bad_design_is_kept_as_read_and_the_default_used() {
    for bad in [json!("wide"), json!({"slots": 0}), json!({"columns": 9})] {
        let mut extras = Map::new();
        extras.insert(GRID_FIELD.to_owned(), bad.clone());
        assert_eq!(take_grid(&mut extras), GridDesign::default());
        assert_eq!(extras.get(GRID_FIELD), Some(&bad));
    }
    // No field at all is the default too.
    assert_eq!(take_grid(&mut Map::new()), GridDesign::default());
}

#[test]
fn whole_numbers_only_replace_counts() {
    // A float with no fraction replaces a count as an integer; others pass through.
    assert_eq!(whole_if_counted(&json!(3), json!(4.0)), json!(4));
    assert_eq!(whole_if_counted(&json!(3), json!(4.5)), json!(4.5));
    assert_eq!(whole_if_counted(&json!(3.5), json!(4.0)), json!(4.0));
    assert_eq!(whole_if_counted(&json!(3), json!(-1.0)), json!(-1.0));
}

#[test]
fn an_old_save_with_tight_spacings_and_no_box_sizes_keeps_its_grid() {
    // A save from before box sizes: pit spacing at its 4 m minimum, row gap at 5 m.
    let mut extras = Map::new();
    extras.insert(
        GRID_FIELD.to_owned(),
        json!({"slots": 6, "pitSpacingM": 4.0, "rowGapM": 5.0, "columnGapM": 2.0}),
    );
    let design = take_grid(&mut extras);
    assert_eq!(design.slots, 6);
    assert_eq!(design.shape.pit_spacing_m, 4.0);
    assert_eq!(design.shape.row_gap_m, 5.0);
    // Sizes shrank to fit; the grid was not replaced by the default.
    assert_eq!(design.shape.box_length_m, 4.0);
    assert_eq!(design.shape.slot_width_m, 2.0);
    assert!(extras.is_empty());
}

#[test]
fn an_old_save_without_a_stagger_keeps_the_drop_it_drew() {
    // Row gap 12 m drew a 6 m stagger before the setting existed.
    let mut extras = Map::new();
    extras.insert(GRID_FIELD.to_owned(), json!({"rowGapM": 12.0}));
    assert_eq!(take_grid(&mut extras).shape.stagger_m, 6.0);
    // A save that names a stagger keeps it.
    extras.insert(
        GRID_FIELD.to_owned(),
        json!({"rowGapM": 12.0, "staggerM": 1.0}),
    );
    assert_eq!(take_grid(&mut extras).shape.stagger_m, 1.0);
}

#[test]
fn the_stagger_is_set_by_name_and_refused_past_half_the_row_spacing() {
    let mut doc = Document::default();
    doc.set_grid_setting("staggerM", json!(2.0)).unwrap();
    assert_eq!(doc.grid().shape.stagger_m, 2.0);
    assert!(doc.set_grid_setting("staggerM", json!(5.0)).is_err());
    assert_eq!(doc.grid().shape.stagger_m, 2.0);
}
