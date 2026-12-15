## Unit tests for ui/track_card.gd.
extends "res://tests/unit_test.gd"

const TrackCard := preload("res://ui/track_card.gd")
const LayoutPanel := preload("res://ui/layout_panel.gd")
const ElementList := preload("res://ui/element_list.gd")


## A card composed of a real track panel and elements list.
func _card() -> VBoxContainer:
	var session := TrackSession.new()
	var track: VBoxContainer = LayoutPanel.new()
	var elements: VBoxContainer = ElementList.new()
	var card: VBoxContainer = add(TrackCard.new())
	card.compose(track, elements)
	track.setup(session)
	elements.setup(session)
	return card


func test_compose_stacks_the_track_settings_above_the_elements() -> void:
	var card := _card()
	check(card.composed, "not composed")
	check(card.get_child(0) == card.track_part and card.get_child(1) == card.elements_part, "order")


func test_hide_headings_hides_only_the_track_heading() -> void:
	var card := _card()
	card.hide_headings()
	check(not card.track_part.get_child(0).visible, "track heading shown")
	check(card.elements_part.get_child(0).visible, "elements heading hidden")


func test_hide_headings_before_compose_does_nothing() -> void:
	var card: VBoxContainer = add(TrackCard.new())
	card.hide_headings()
	check(not card.composed, "composed")


func test_the_card_has_no_edit_switch_of_its_own() -> void:
	var card := _card()
	check(card.shows_edit_switch, "flag default")
