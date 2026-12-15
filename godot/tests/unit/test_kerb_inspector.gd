## Unit tests for ui/kerb_inspector.gd.
extends "res://tests/unit_test.gd"

const KerbPanel := preload("res://ui/kerb_panel.gd")
const KerbInspector := preload("res://ui/kerb_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector over a card on the stadium with one kerb added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(KerbPanel.new())
	panel.setup(Helpers.stadium())
	panel.add_kerb(panel.session.edge(TrackSession.EDGE_LEFT)[10])
	var inspector: VBoxContainer = add(KerbInspector.new())
	inspector.kerb_panel = panel
	inspector.setup(panel.session)
	return inspector


func test_shows_the_selected_kerb_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == KerbInspector.TITLE_TEXT % 1, "title")
	check(inspector.length_label.text == KerbInspector.LENGTH_TEXT % 20.0, "length: " + inspector.length_label.text)
	check(inspector.side_menu.selected == 0, "side")
	check(inspector.profile_menu.item_count == TrackSession.kerb_profiles().size(), "profiles from the core")
	check(inspector.profile_menu.get_item_text(1) == TrackSession.kerb_profile_labels()[1], "labels from the core")
	check(inspector.width_spin.max_value == TrackSession.kerb_max_width(), "width range from the core")
	check(inspector.width_spin.min_value == TrackSession.kerb_min_width(), "width range from the core")
	check(inspector.height_spin.max_value == TrackSession.kerb_max_height(), "height range from the core")
	inspector.kerb_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_controls_edit_the_kerb_and_remove_removes_it() -> void:
	var inspector := _inspector()
	inspector.width_spin.value = 1.5
	inspector.height_spin.value = 0.1
	inspector.side_menu.item_selected.emit(1)
	inspector.profile_menu.item_selected.emit(2)
	var kerb: Dictionary = inspector.session.kerbs()[0]
	check(kerb["width"] == 1.5 and is_equal_approx(kerb["height"], 0.1), "not sized: %s" % kerb)
	check(kerb["side"] == "right" and kerb["profile"] == TrackSession.kerb_profiles()[2], "not changed: %s" % kerb)
	check(not inspector.set_width(99.0), "bad width accepted")
	check(inspector.set_side("left") and inspector.set_profile("flat"), "side or profile refused")
	check(inspector.set_height(0.0), "zero height refused")
	inspector.remove_button.pressed.emit()
	check(inspector.session.kerbs().is_empty(), "not removed")


func test_labelled_rows_hold_their_control() -> void:
	var spin := SpinBox.new()
	var row: HBoxContainer = add(KerbInspector._labelled("Width", spin))
	check(row.get_child_count() == 2 and row.get_child(1) == spin, "row")
