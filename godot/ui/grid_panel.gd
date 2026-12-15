## The Grid and pits card (T-023, SURF-4): the grid's slot count, columns, row style,
## pole side and gaps, and the pit boxes beside the road (count, side, spacing, gap
## from the road edge and first box). Every label and limit comes from the extension
## (NFR-18); the map shows the result at the start line straight away.
extends "res://ui/panel.gd"

const FieldGroup := preload("res://ui/field_group.gd")

## Setting groups, as TrackSession.grid_settings() names them.
const GRID_GROUP := "grid"
const PITS_GROUP := "pits"
## Words shown in the card.
const HINT_TEXT := "Export places as many slots and boxes as the start straight holds, up to these counts. The map shows them at the start line."
const LANE_TEXT := "This track's pit lane has its own boxes, set in the Pit lane card; these box settings apply only without one."

var grid_fields: VBoxContainer = FieldGroup.new()
var pit_fields: VBoxContainer = FieldGroup.new()
var lane_note := Label.new()
var hint := Label.new()


func _build() -> void:
	add_child(heading("Grid and pits"))
	grid_fields.changed.connect(set_setting)
	add_child(grid_fields)
	add_child(heading("Pit boxes"))
	lane_note.text = LANE_TEXT
	_mute(lane_note)
	add_child(lane_note)
	pit_fields.changed.connect(set_setting)
	add_child(pit_fields)
	hint.text = HINT_TEXT
	_mute(hint)
	add_child(hint)


## Shows the design's current settings, and the pit lane note when a lane holds the boxes.
func refresh() -> void:
	grid_fields.show_fields(session.grid_settings(GRID_GROUP))
	pit_fields.show_fields(session.grid_settings(PITS_GROUP))
	lane_note.visible = session.grid_pits_on_lane()


## Sets grid setting `field_name` to `value` (one undo step per setting).
func set_setting(field_name: String, value: Variant) -> bool:
	return report(session.set_grid_setting(field_name, value))


## Makes `label` wrap and use the muted text colour.
static func _mute(label: Label) -> void:
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
