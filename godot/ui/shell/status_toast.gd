## The status toast at the top centre of the canvas (B-05): a message with a close
## button that clears itself after a few seconds, so an error cannot cover the map
## for minutes. Every message is also kept in a history (`log`, Help > Message history).
extends PanelContainer

const EditorTheme := preload("res://ui/editor_theme.gd")
const StatusLog := preload("res://ui/shell/status_log.gd")

## Seconds a message stays before it clears itself.
const DISMISS_S := 6.0
## The close button's text and tooltip.
const CLOSE_TEXT := "×"
const CLOSE_TIP := "Dismiss"
## Colour of a plain message (an error uses the theme's error colour).
const NORMAL_COLOUR := Color.WHITE

## The message text.
var label := Label.new()
## Clears the toast at once.
var close_button := Button.new()
## Clears the toast when it runs out.
var timer := Timer.new()
## Everything shown so far.
var log: RefCounted = StatusLog.new()


func _init() -> void:
	add_theme_stylebox_override("panel", EditorTheme.floating(EditorTheme.PADDING_CONTROL_X))
	var row := HBoxContainer.new()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.visible = false
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	close_button.text = CLOSE_TEXT
	close_button.tooltip_text = CLOSE_TIP
	close_button.flat = true
	close_button.size_flags_vertical = Control.SIZE_SHRINK_BEGIN
	close_button.pressed.connect(dismiss)
	row.add_child(close_button)
	add_child(row)
	timer.one_shot = true
	timer.wait_time = DISMISS_S
	timer.timeout.connect(dismiss)
	add_child(timer)
	visible = false


## Shows `message` (an empty one clears the toast) and starts the countdown to clearing it.
## Messages are added to the history with the time of day.
func show_message(message: String, is_error: bool) -> void:
	if message == "":
		dismiss()
		return
	label.text = message
	label.visible = true
	label.add_theme_color_override("font_color", EditorTheme.COLOUR_ERROR if is_error else NORMAL_COLOUR)
	visible = true
	timer.start()
	log.add(message, is_error, Time.get_time_string_from_system())


## Clears the toast now; the history keeps what it showed.
func dismiss() -> void:
	timer.stop()
	label.text = ""
	label.visible = false
	visible = false
