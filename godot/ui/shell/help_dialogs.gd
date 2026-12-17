## The Help menu's dialogs: Getting started (the build order), the keyboard shortcuts
## (listed from the command list, so they can never go stale), message history and About.
extends RefCounted

## Title and size of the Getting started dialog.
const START_TITLE := "Getting started"
const START_SIZE := Vector2i(520, 480)
## The build order, one step each; the numbers are added when shown (U-27). Tool names
## and keys match the dock (ui/shell/tools.gd).
const START_STEPS := [
	"Layout: open the Track tool (1) and add straights and corners until the road looks right.",
	"Close the loop: Auto-close joins the ends into a circuit, so cars can run laps.",
	"Start/finish: tick \"Start/finish here\" on a straight, or drag the checkered line along it.",
	"Elevation: press H and drag points on the road edges to add climbs, crests and dips.",
	"Road profile: press C to crown or camber the road along its length.",
	"Surfaces: Kerbs (K), Drivable areas (A) and Land terrain (T) shape what is beside the road.",
	"Walls (W): add concrete or tyre walls beside the road. A wall stands 3 m out; hold Shift to place it further.",
	"Trees (V): add a band of trees beside the road with two clicks. Trees keep clear of the road, drivable areas and walls; hold Shift to start the band further out.",
	"Race features: Racing line (L), Pit lane (P), Grid and pits (G) and Timing (S).",
	"Check it: the 3D preview shows the track as exported. Ctrl+K finds any tool or object.",
	"Export: File > Export to writes the track for the sim. Fix any warning shown first.",
]
## The step line; %d is its number and %s its text.
const START_STEP_TEXT := "%d.  %s"
## Title and size of the shortcuts dialog.
const SHORTCUTS_TITLE := "Keyboard shortcuts"
const SHORTCUTS_SIZE := Vector2i(460, 520)
## Title and size of the message history dialog.
const HISTORY_TITLE := "Message history"
const HISTORY_SIZE := Vector2i(520, 360)
## Map keys that are not commands (the map handles them itself).
const MAP_KEYS := [["Q / E", "Turn the map"], ["Drag, wheel, pinch", "Pan and zoom the map"]]
## About text; %s is the app's version (the same one in the installer's file name).
const ABOUT_TEXT := "Sim Track Builder\nA track authoring tool for Formula Libre and Assetto Corsa.\nVersion %s"


## [key text, label] for every command with a key, in list order, then the map keys.
static func shortcut_rows(commands: RefCounted) -> Array:
	var rows := []
	for entry: RefCounted in commands.all():
		if entry.shortcut_text() != "" and entry.menu != "":
			rows.append([entry.shortcut_text(), entry.label])
	rows.append_array(MAP_KEYS)
	return rows


## The Getting started dialog: the ten-step build order, numbered.
static func getting_started_dialog() -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = START_TITLE
	dialog.size = START_SIZE
	var scroll := ScrollContainer.new()
	var steps := VBoxContainer.new()
	steps.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for k in START_STEPS.size():
		var label := Label.new()
		label.text = START_STEP_TEXT % [k + 1, START_STEPS[k]]
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		steps.add_child(label)
	scroll.add_child(steps)
	dialog.add_child(scroll)
	return dialog


## A dialog listing the shortcuts in two columns.
static func shortcuts_dialog(commands: RefCounted) -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = SHORTCUTS_TITLE
	dialog.size = SHORTCUTS_SIZE
	var scroll := ScrollContainer.new()
	var grid := GridContainer.new()
	grid.columns = 2
	for row: Array in shortcut_rows(commands):
		for text: String in [row[1], row[0]]:
			var label := Label.new()
			label.text = text
			label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
			grid.add_child(label)
	scroll.add_child(grid)
	grid.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	dialog.add_child(scroll)
	return dialog


## The About dialog.
static func about_dialog() -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = "About"
	dialog.dialog_text = ABOUT_TEXT % TrackSession.core_version()
	return dialog


## The message history dialog: every status message so far, newest first (B-05).
static func history_dialog(log: RefCounted) -> AcceptDialog:
	var dialog := AcceptDialog.new()
	dialog.title = HISTORY_TITLE
	dialog.size = HISTORY_SIZE
	var scroll := ScrollContainer.new()
	var label := Label.new()
	label.text = log.text()
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(label)
	dialog.add_child(scroll)
	return dialog
