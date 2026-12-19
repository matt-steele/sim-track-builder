## The Blender status strip (TP-141 phase 2): a heading, a detail line, a progress bar while
## a download runs and one button with the fix. Both the Export dialog and Preferences > Export
## show one. It only draws a BlenderStatus and reports the button; the owner reads the status
## and does the work.
extends PanelContainer

const BlenderStatus := preload("res://ui/shell/blender_status.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")

## The button was pressed: `downloading` is true when it is the cancel button.
signal action_pressed(downloading: bool)

## Width the detail text wraps at, pixels.
const TEXT_WIDTH := 300.0
## Colours of the heading dot by state.
const DOT_READY := Color(0.24, 0.70, 0.44)
const DOT_FIX := Color(0.88, 0.65, 0.23)
const DOT_BAD := Color(0.90, 0.34, 0.29)
const DOT_BUSY := Color(0.43, 0.63, 1.0)

var heading := Label.new()
var detail := Label.new()
var bar := ProgressBar.new()
var button := Button.new()
## The status drawn now (null before the first `show_status`).
var status: RefCounted


func _init() -> void:
	var row := HBoxContainer.new()
	var texts := VBoxContainer.new()
	texts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	detail.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	detail.custom_minimum_size.x = TEXT_WIDTH
	detail.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	bar.show_percentage = false
	for part: Control in [heading, detail, bar]:
		texts.add_child(part)
	row.add_child(texts)
	button.pressed.connect(_on_pressed)
	row.add_child(button)
	add_child(row)


## Draws `new_status` (a BlenderStatus).
func show_status(new_status: RefCounted) -> void:
	status = new_status
	heading.text = new_status.headline()
	heading.add_theme_color_override("font_color", _colour_for(new_status))
	detail.text = new_status.detail()
	detail.visible = not detail.text.is_empty()
	bar.visible = new_status.state == BlenderStatus.State.DOWNLOADING
	bar.value = new_status.fraction * bar.max_value
	button.text = new_status.action_text()
	button.visible = not button.text.is_empty()


## The heading colour for `for_status`.
func _colour_for(for_status: RefCounted) -> Color:
	match for_status.state:
		BlenderStatus.State.READY:
			return DOT_READY
		BlenderStatus.State.DOWNLOADING:
			return DOT_BUSY
		BlenderStatus.State.UNAVAILABLE:
			return DOT_BAD
	return DOT_FIX if for_status.offers_download() else DOT_BAD


## The button was pressed.
func _on_pressed() -> void:
	action_pressed.emit(status != null and status.state == BlenderStatus.State.DOWNLOADING)
