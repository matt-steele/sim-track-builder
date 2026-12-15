## The Track tool's page (T-100): the whole-track settings above the elements list,
## in one card, so the two views of the layout need one icon and one key. It owns
## no state; each part is a panel of its own that the editor still refreshes.
extends VBoxContainer

const ToolCard := preload("res://ui/shell/tool_card.gd")

## Pixels of space between the track settings and the elements list.
const SECTION_GAP := 10

## The whole-track settings panel (ui/layout_panel.gd).
var track_part: Control
## The elements list panel (ui/element_list.gd).
var elements_part: Control
## True while the card's parts are stacked, so the tool card can hide the first heading.
var composed := false
## Set by the tool shell, like every panel's: the card has no edit switch of its own.
var shows_edit_switch := true


func _init() -> void:
	add_theme_constant_override("separation", SECTION_GAP)


## Stacks the track settings `track` above the elements list `elements`.
func compose(track: Control, elements: Control) -> void:
	track_part = track
	elements_part = elements
	add_child(track)
	add_child(elements)
	composed = true


## Hides the track settings' own heading, since the card's header already says "Track".
## The elements list keeps its heading, which names that section. Called when the tool opens.
func hide_headings() -> void:
	if composed:
		ToolCard.hide_own_heading(track_part)
