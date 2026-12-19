## Parses and compares "major.minor.patch" version texts, the form `format_version` and
## `min_runtime_version` use in a .stbg manifest (docs/stbg/README.md, STBG-NFR-3).
## Loader layer: engine-free data handling only.
extends RefCounted

## Number of dot-separated parts in a version.
const PART_COUNT := 3


## Returns the `[major, minor, patch]` of `text`, or an empty array when it is not a version.
static func parse(text: String) -> PackedInt32Array:
	# Split on dots and require exactly three parts.
	var parts := text.split(".")
	var parsed := PackedInt32Array()
	if parts.size() != PART_COUNT:
		return parsed
	# Every part must be plain digits, so "1.x.0" and "-1.0.0" are refused.
	for part in parts:
		if not part.is_valid_int() or part.begins_with("-") or part.begins_with("+"):
			return PackedInt32Array()
		parsed.append(part.to_int())
	return parsed


## Returns -1, 0 or 1 as version `a` is older than, equal to or newer than `b`.
## Both must be valid versions.
static func compare(a: PackedInt32Array, b: PackedInt32Array) -> int:
	# The first differing part decides.
	for index in range(PART_COUNT):
		if a[index] != b[index]:
			return -1 if a[index] < b[index] else 1
	return 0
