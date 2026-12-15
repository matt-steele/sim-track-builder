## The history of status messages (B-05): every message the status toast showed, newest
## last, so one that cleared itself can still be read (Help > Message history). The list is
## bounded, so a long session cannot grow it without end.
extends RefCounted

## Most messages kept; older ones are dropped.
const LIMIT := 100
## One line of the history; %s are the time, the kind and the message.
const LINE_TEXT := "%s  %s%s"
## Shown before an error's text.
const ERROR_TAG := "Error: "
## Shown by the history dialog when there is nothing to list.
const EMPTY_TEXT := "No messages yet."

## The messages, oldest first: dictionaries with `time`, `message` and `error`.
var entries: Array[Dictionary] = []


## Adds a message made at `time` (text such as "14:32:05"); empty messages are not kept.
func add(message: String, is_error: bool, time: String) -> void:
	if message == "":
		return
	entries.append({"time": time, "message": message, "error": is_error})
	if entries.size() > LIMIT:
		entries.pop_front()


## One text line per message, newest first, for the history dialog.
func lines() -> PackedStringArray:
	var out := PackedStringArray()
	for i in range(entries.size() - 1, -1, -1):
		var entry := entries[i]
		out.append(LINE_TEXT % [entry["time"], ERROR_TAG if entry["error"] else "", String(entry["message"]).replace("\n", " ")])
	return out


## The whole history as dialog text.
func text() -> String:
	return EMPTY_TEXT if entries.is_empty() else "\n".join(lines())
