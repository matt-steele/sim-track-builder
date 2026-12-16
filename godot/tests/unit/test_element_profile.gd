## Unit tests for ui/element_profile.gd.
extends "res://tests/unit_test.gd"

const ElementProfile := preload("res://ui/element_profile.gd")


## A section with element `selected` selected.
func _section(selected: int) -> VBoxContainer:
	var s := TrackSession.new()
	s.select(selected)
	var section: VBoxContainer = add(ElementProfile.new())
	section.setup(s)
	return section


func test_build_offers_every_preset_and_a_default_ramp() -> void:
	var section := _section(1)
	check(section.preset_option.item_count == TrackSession.profile_preset_ids().size(), "presets")
	check_near(section.ramp_spin.metric_value(), section.DEFAULT_RAMP_M, "ramp", 0.5)


func test_camber_is_offered_only_for_a_corner() -> void:
	check(_section(1).camber_button.visible, "no camber for a corner")
	var straight := _section(0)
	check(not straight.camber_button.visible, "camber offered for a straight")
	straight.session.select(-1)
	straight.refresh()
	check(not straight.camber_button.visible, "camber offered with nothing selected")


func test_apply_holds_the_preset_over_the_element() -> void:
	var section := _section(1)
	section.preset_option.select(TrackSession.profile_preset_ids().find("camberRight"))
	check(section.apply_preset(), "apply refused")
	var slices: Array = section.session.profile_slices()
	check(slices.size() >= 2 and slices.any(func(v: Dictionary) -> bool: return v["preset"] == "camberRight"), "preset not applied")
	section.session.select(-1)
	check(not section.apply_preset(), "unknown element accepted")


func test_camber_corner_banks_a_corner_and_refuses_a_straight() -> void:
	var section := _section(1)
	check(section.camber_corner(), "camber refused")
	check(section.session.profile_slices().any(func(v: Dictionary) -> bool: return str(v["preset"]).begins_with("camber")), "not cambered")
	section.session.select(0)
	check(not section.camber_corner(), "straight cambered")
