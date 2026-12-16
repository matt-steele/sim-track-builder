## Base for the editor's side panels. A panel edits the shared TrackSession and
## reports each edit: `edited` after a success, `failed` with the reason otherwise.
## The editor then refreshes every panel and the view from the session.
extends VBoxContainer

## An edit succeeded; everything shown should be refreshed from the session.
signal edited
## The selection changed (not an edit): everything shown should be refreshed.
signal selection_changed
## An edit was refused; `message` says why.
signal failed(message: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
## Display units, for panels that show lengths (ui/units.gd).
const Units := preload("res://ui/units.gd")

## Spacing between rows, pixels.
const GAP := EditorTheme.SPACING_FIELD

## Lines a status label reserves, so a panel's buttons below it stay put when the text wraps.
const STATE_LINES := 2

## The track being edited, shared by every panel.
var session: TrackSession
## Whether the panel shows its own "Edit on map" switch. The tool shell turns it off,
## because opening a tool there is its edit mode.
var shows_edit_switch := true
## Remembered choices (ui/preferences.gd or anything with the same methods); null means none are kept.
var prefs: RefCounted


func _init() -> void:
	add_theme_constant_override("separation", GAP)


## Gives the panel the session to edit and builds its controls.
func setup(track_session: TrackSession) -> void:
	session = track_session
	_build()
	refresh()


## Creates the panel's controls. Panels override this.
func _build() -> void:
	pass


## Shows the session's current state without reporting edits. Panels override this.
func refresh() -> void:
	pass


## The remembered text for `key`, or `fallback` when nothing is remembered.
func remembered(key: String, fallback := "") -> String:
	return fallback if prefs == null else prefs.get_text(key, fallback)


## The remembered folder for `key` if it still exists, else `fallback`.
func remembered_folder(key: String, fallback := "") -> String:
	return fallback if prefs == null else prefs.folder(key, fallback)


## Remembers `value` under `key`, if preferences are kept.
func remember(key: String, value: String) -> void:
	if prefs != null:
		prefs.set_text(key, value)


## Reports an edit call's result (empty means success); returns true on success.
func report(error: String) -> bool:
	if error == "":
		edited.emit()
		return true
	failed.emit(error)
	return false


## A small-caps section heading.
static func heading(text: String) -> Label:
	var label := Label.new()
	label.text = text.to_upper()
	label.theme_type_variation = EditorTheme.HEADING_VARIATION
	return label


## Makes `label` wrap and always take `STATE_LINES` lines of height (U-21: a primary action
## button must not move when the status text gets shorter or longer). The height is set
## again when the label enters the tree, where the editor theme's font is known.
static func reserve_lines(label: Label) -> void:
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	var apply := func() -> void:
		var font := label.get_theme_font("font")
		var line := font.get_height(label.get_theme_font_size("font_size"))
		# Lines are drawn with the theme's spacing between them, so count it too.
		label.custom_minimum_size.y = STATE_LINES * line + (STATE_LINES - 1) * label.get_theme_constant("line_spacing")
	apply.call()
	label.tree_entered.connect(apply)
