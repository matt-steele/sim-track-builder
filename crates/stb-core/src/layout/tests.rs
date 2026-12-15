
#[test]
fn set_width_changes_every_element_kind() {
    for mut element in [
        crate::editor::new_element(crate::editor::ElementKind::Straight, 10.0),
        crate::editor::new_element(crate::editor::ElementKind::Corner, 10.0),
        crate::editor::new_element(crate::editor::ElementKind::Chicane, 10.0),
    ] {
        element.set_width_m(13.0);
        assert_eq!(element.width_m(), 13.0);
    }
}
