## Turns a file name from a manifest into a path inside the package folder, refusing any name
## that could reach outside it. A .stbg is downloaded content, so its names are untrusted
## (docs/stbg FORMAT.md: names are relative, use `/`, never contain `..` or start with `/`).
## Loader layer: engine-free.


## The reason `name` is not a safe package-relative path, or "" when it is safe.
static func problem(name: String) -> String:
	if name.is_empty():
		return "empty file name"
	if name.begins_with("/") or name.contains("\\") or name.contains(":"):
		return "'%s' is not a relative path with / separators" % name
	if ".." in name.split("/"):
		return "'%s' climbs out of the package" % name
	return ""


## `folder` joined with `name`, or "" with the reason added to `errors` when `name` is unsafe.
static func join(folder: String, name: String, errors: Array[String]) -> String:
	var reason := problem(name)
	if not reason.is_empty():
		errors.append(reason)
		return ""
	return folder.path_join(name)
