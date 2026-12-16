## Unit tests for ui/tree_inspector.gd.
extends "res://tests/unit_test.gd"

const TreePanel := preload("res://ui/tree_panel.gd")
const TreeInspector := preload("res://ui/tree_inspector.gd")
const Helpers := preload("res://tests/helpers.gd")


## An inspector and its Trees card on the stadium, with one band added and selected.
func _inspector() -> VBoxContainer:
	var panel: VBoxContainer = add(TreePanel.new())
	var session := Helpers.stadium()
	panel.setup(session)
	panel.select_band(Helpers.add_tree_band(session))
	var inspector: VBoxContainer = add(TreeInspector.new())
	inspector.tree_panel = panel
	inspector.setup(session)
	return inspector


## The selected band as the session gives it.
func _band(inspector: VBoxContainer) -> Dictionary:
	return inspector.tree_panel.selected_view(inspector.session.tree_bands())


func test_shows_the_selected_band_and_hides_without_one() -> void:
	var inspector := _inspector()
	check(inspector.visible, "hidden with a selection")
	check(inspector.title.text == TreeInspector.TITLE_TEXT % 1, "title")
	check(inspector.side_picker.selected == 1, "side")
	check(inspector.rule_spins.size() == TrackSession.tree_rule_names().size(), "a box per rule")
	check(inspector.weight_spins.size() == TrackSession.tree_species_names().size(), "a box per species")
	check_near(inspector.rule_spins["depthM"].value, 30.0, "depth")
	check_near(inspector.rule_spins["densityPerHa"].value, 150.0, "density")
	check(not inspector.error_label.visible, "error shown")
	inspector.tree_panel.clear_selection()
	inspector.refresh()
	check(not inspector.visible, "shown without a selection")


func test_every_control_edits_the_band() -> void:
	var inspector := _inspector()
	check(inspector.set_side(0), "side")
	check(inspector.set_rule("depthM", 50.0), "depth")
	check(inspector.set_rule("heightScale", 1.5), "height scale")
	check(inspector.set_weight("shrub", 2.0), "weight")
	check(inspector.set_seed(9), "seed")
	var band := _band(inspector)
	check(band["side"] == "left" and band["rules"]["depthM"] == 50.0, "side or depth")
	check(band["rules"]["heightScale"] == 1.5 and band["weights"]["shrub"] == 2.0, "scale or weight")
	inspector.refresh()
	check(inspector.reseed() and _band(inspector)["seed"] == 10, "reseed")
	check(not inspector.set_rule("depthM", -1.0), "a bad depth was taken")


func test_the_spins_edit_and_the_ranges_come_from_the_core() -> void:
	var inspector := _inspector()
	var range_of: Vector2 = TrackSession.tree_rule_range("densityPerHa")
	check(inspector.rule_spins["densityPerHa"].max_value == range_of.y, "density range")
	inspector.rule_spins["densityPerHa"].value = 200.0
	check(_band(inspector)["rules"]["densityPerHa"] == 200.0, "density box")
	inspector.weight_spins["pine"].value = 1.0
	check(_band(inspector)["weights"]["pine"] == 1.0, "weight box")
	check(inspector.seed_spin.max_value == TrackSession.tree_max_seed(), "seed range")


func test_next_seed_wraps_after_the_largest() -> void:
	check(TreeInspector.next_seed(4) == 5, "next")
	check(TreeInspector.next_seed(TrackSession.tree_max_seed()) == 0, "wrap")


func test_remove_button_removes_the_band() -> void:
	var inspector := _inspector()
	inspector.remove_button.pressed.emit()
	check(inspector.session.tree_bands().is_empty(), "not removed")
