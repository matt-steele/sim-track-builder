## The open tool's card (C+ design): floats at the top-left of the canvas and shows
## one tool's panel at a time. The tools' panels are added once as pages and
## shown or hidden, so each keeps its state while another tool is open.
extends "res://ui/shell/floating_card.gd"

## Id of the remembered position.
const CARD_ID := "tool_card"

## The tool showing, or "" while the card is closed.
var open_id := ""
## Each tool's page (a box holding its panel), by tool id.
var pages := {}


func _init() -> void:
	super()
	card_id = CARD_ID
	visible = false


## Adds tool `id`'s panel as a page, hidden until the tool opens.
func add_page(id: String, panel: Control) -> void:
	var page := VBoxContainer.new()
	page.visible = false
	page.add_child(panel)
	content.add_child(page)
	pages[id] = page


## Shows tool `tool` (an entry of ui/shell/tools.gd) and opens the card.
func show_tool(tool: Dictionary) -> void:
	open_id = tool["id"]
	set_header(tool["title"], tool["icon"])
	for id: String in pages:
		pages[id].visible = id == open_id
	var panel: Node = pages[open_id].get_child(0)
	# A card of several panels hides its own headings; any other hides its first.
	if panel.has_method("hide_headings"):
		panel.hide_headings()
	else:
		hide_own_heading(panel)
	visible = true
	fit_height()


## Closes the card.
func close() -> void:
	open_id = ""
	visible = false


## Hides `panel`'s own heading (its first child, when that is a section heading),
## since the card's header already names the tool. Panels build their controls
## after being added, so this runs when the tool opens.
static func hide_own_heading(panel: Node) -> void:
	var first := panel.get_child(0) if panel.get_child_count() > 0 else null
	if first is Label and first.theme_type_variation == EditorTheme.HEADING_VARIATION:
		first.visible = false
