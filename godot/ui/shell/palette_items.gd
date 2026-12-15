## What the Ctrl+K palette lists: every tool, every command (with its menu and
## key as a hint), and the objects on the track (elements, kerbs, walls). Each
## entry is {label, hint, action}; kerbs and walls are labelled as in their tools' lists; choosing an object opens its tool and selects it.
extends RefCounted

const Tools := preload("res://ui/shell/tools.gd")
const KerbPanel := preload("res://ui/kerb_panel.gd")
const WallPanel := preload("res://ui/wall_panel.gd")

## Hints shown beside entries.
const TOOL_HINT := "Tool · %s"
const ELEMENT_LABEL := "Element %d · %s"
const OBJECT_HINT := "On the track"


## Every entry for `editor` (main.gd), tools first, then commands, then objects.
static func build(editor: Control) -> Array:
	var entries := []
	for tool: Dictionary in Tools.TOOLS:
		entries.append({"label": tool["title"], "hint": TOOL_HINT % OS.get_keycode_string(tool["key"]),
			"action": editor.tools.open.bind(tool["id"])})
	for entry: RefCounted in editor.commands.for_palette():
		if entry.id.begins_with("tool_"):
			continue
		var parts := [entry.menu, entry.shortcut_text()].filter(func(t: String) -> bool: return t != "")
		var hint := " · ".join(PackedStringArray(parts))
		entries.append({"label": entry.label, "hint": hint, "action": editor.commands.run.bind(entry.id)})
	entries.append_array(objects(editor))
	return entries


## The track's elements, kerbs and walls; choosing one opens its tool and selects it.
static func objects(editor: Control) -> Array:
	var entries := []
	var session: TrackSession = editor.session
	for i in session.element_count():
		entries.append({"label": ELEMENT_LABEL % [i + 1, session.summary(i)], "hint": OBJECT_HINT,
			"action": select_object.bind(editor, Tools.ELEMENTS_ID, editor.pick.bind(i))})
	var kerbs: Array = session.kerbs()
	for i in kerbs.size():
		entries.append({"label": KerbPanel.row_text(kerbs[i]), "hint": OBJECT_HINT,
			"action": select_object.bind(editor, "kerbs", editor.pick_kerb.bind(kerbs[i]["id"]))})
	var walls: Array = session.walls()
	for i in walls.size():
		entries.append({"label": WallPanel.row_text(walls[i]), "hint": OBJECT_HINT,
			"action": select_object.bind(editor, "walls", editor.pick_wall.bind(walls[i]["id"]))})
	return entries


## Opens tool `tool_id`, then runs `select` to pick the object in it.
static func select_object(editor: Control, tool_id: String, select: Callable) -> void:
	editor.tools.open(tool_id)
	select.call()
