//! Unit tests for the parent module.
use super::*;
use crate::editor::GRID_SETTINGS;

#[test]
fn every_setting_has_one_field_with_its_value() {
    let design = GridDesign::default();
    let grid = grid_fields(&design, GridFieldGroup::Grid);
    let pits = grid_fields(&design, GridFieldGroup::Pits);
    // The two groups list every setting once between them, none without a value.
    let mut names: Vec<_> = grid.iter().chain(&pits).map(|f| f.name).collect();
    assert_eq!(names.len(), GRID_SETTINGS.len());
    names.sort_unstable();
    let mut all = GRID_SETTINGS.to_vec();
    all.sort_unstable();
    assert_eq!(names, all);
    assert!(grid.iter().chain(&pits).all(|f| !f.value.is_null()));
    assert_eq!(grid[0].name, "slots");
    assert_eq!(grid[0].value, Value::from(12));
    assert_eq!(pits[0].name, "boxes");
}

#[test]
fn sliders_cover_the_limits_and_choices_hold_the_value() {
    let design = GridDesign::default();
    for field in grid_fields(&design, GridFieldGroup::Grid)
        .into_iter()
        .chain(grid_fields(&design, GridFieldGroup::Pits))
    {
        match field.control {
            Control::Slider { min, max, .. } => {
                let v = field.value.as_f64().unwrap();
                assert!((min..=max).contains(&v), "{} = {v}", field.name);
            }
            Control::Choice(options) => {
                let v = field.value.as_str().unwrap();
                assert!(options.iter().any(|(value, _)| *value == v), "{v}");
            }
        }
    }
}

#[test]
fn the_first_box_slider_reaches_behind_the_line() {
    // T-074: the slider runs from the grid-side limit to the far limit.
    let pits = grid_fields(&GridDesign::default(), GridFieldGroup::Pits);
    let first = pits.iter().find(|f| f.name == "pitFirstM").unwrap();
    match first.control {
        Control::Slider { min, max, .. } => {
            assert_eq!((min, max), (MIN_PIT_FIRST_M, MAX_PIT_FIRST_M));
        }
        Control::Choice(_) => panic!("pitFirstM is a slider"),
    }
}
