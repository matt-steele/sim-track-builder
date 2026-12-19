## The text of the export console: every line the polished export and its Blender build
## printed, each with the time it was added. Bounded so a long build cannot grow it without end.
extends RefCounted

## Sent with each line added.
signal line_added(line: String)

## Most lines kept; older ones are dropped.
const LIMIT := 5000
## How a line the editor itself added is shown; %s is the time, then the text.
const EDITOR_LINE := "%s editor %s"

## The lines, oldest first.
var lines: PackedStringArray = PackedStringArray()


## Adds a line exactly as given (the build's lines carry their own time and tag).
func add_raw(line: String) -> void:
	lines.append(line)
	if lines.size() > LIMIT:
		lines.remove_at(0)
	line_added.emit(line)


## Adds a line the editor itself wrote, stamped with the current time.
func add(text: String) -> void:
	add_raw(EDITOR_LINE % [Time.get_time_string_from_system(), text])


## Forgets every line.
func clear() -> void:
	lines.clear()


## All lines as one text, for copying and saving.
func text() -> String:
	return "\n".join(lines)
