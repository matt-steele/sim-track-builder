//! Unit tests for the parent module.
use super::*;

#[test]
fn categories_resolve_by_name_and_all_means_every_one() {
    assert_eq!(
        categories_of(ALL_CATEGORIES).unwrap().len(),
        DecorCategory::ALL.len()
    );
    assert_eq!(
        categories_of("lighting").unwrap(),
        vec![DecorCategory::Lighting]
    );
    assert!(categories_of("castles").is_err());
}

#[test]
fn a_plan_is_shown_first_and_applying_adds_what_it_said() {
    let mut session = Session::default();
    let plan = session.auto_place_plan(ALL_CATEGORIES, 0).unwrap();
    assert!(session.structures().is_empty());
    assert!(plan.added > 0);
    let done = session.auto_place_apply(ALL_CATEGORIES, 0).unwrap();
    assert_eq!(done, plan);
    assert_eq!(session.structures().len(), plan.added);
}

#[test]
fn running_again_replaces_what_it_made_and_reports_the_counts() {
    let mut session = Session::default();
    let first = session.auto_place_apply("lighting", 0).unwrap();
    let again = session.auto_place_plan("lighting", 0).unwrap();
    assert_eq!(again.replaced, first.added);
    assert_eq!(again.kept, 0);
}

#[test]
fn skipped_slots_are_named_in_words() {
    let summary = summary_of(&AutoPlacePlan {
        replace: Vec::new(),
        add: Vec::new(),
        kept: 0,
        skipped: [(stb_core::scenery::autoplace::Rule::BrakingBoard, 3)].into(),
    });
    assert_eq!(summary.skipped, vec!["3 braking boards".to_owned()]);
}

#[test]
fn an_unknown_category_is_refused_for_both_steps() {
    let mut session = Session::default();
    assert!(session.auto_place_plan("castles", 0).is_err());
    assert!(session.auto_place_apply("castles", 0).is_err());
}
