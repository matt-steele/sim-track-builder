## Ranks palette entries against what the user typed: a label starting with the
## query beats one containing it, which beats one holding its letters in order
## ("pdk" finds "Place default kerbs"). Case is ignored.
extends RefCounted

## Scores, best first; NO_MATCH leaves the entry out.
const PREFIX := 3
const CONTAINS := 2
const IN_ORDER := 1
const NO_MATCH := 0


## How well `label` matches `query` (an empty query matches everything as a prefix).
static func score(query: String, label: String) -> int:
	var q := query.strip_edges().to_lower()
	var text := label.to_lower()
	if text.begins_with(q):
		return PREFIX
	if text.contains(q):
		return CONTAINS
	return IN_ORDER if _in_order(q, text) else NO_MATCH


## Whether every letter of `q` appears in `text`, in order.
static func _in_order(q: String, text: String) -> bool:
	var at := 0
	for letter in q:
		at = text.find(letter, at)
		if at < 0:
			return false
		at += 1
	return true


## The entries ({label, ...}) matching `query`, best first; ties keep their order.
static func filter(query: String, entries: Array) -> Array:
	var scored := []
	for k in entries.size():
		var value := score(query, entries[k]["label"])
		if value != NO_MATCH:
			scored.append([value, k])
	scored.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0] or (a[0] == b[0] and a[1] < b[1]))
	return scored.map(func(pair: Array) -> Dictionary: return entries[pair[1]])
