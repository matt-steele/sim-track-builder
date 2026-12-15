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

## Spacing between rows, pixels.
const GAP := 6
## Font size of section headings, pixels.
const HEADING_FONT_SIZE := 16

## The track being edited, shared by every panel.
var session: TrackSession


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


## Reports an edit call's result (empty means success); returns true on success.
func report(error: String) -> bool:
	if error == "":
		edited.emit()
		return true
	failed.emit(error)
	return false


## A bold-looking section heading.
static func heading(text: String) -> Label:
	var label := Label.new()
	label.text = text
	label.add_theme_font_size_override("font_size", HEADING_FONT_SIZE)
	return label
