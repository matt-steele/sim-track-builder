## The editor's line icons (menu-free chrome: view column, tool dock, card headers).
## Each is a small 24x24 SVG path drawn by us, kept here as text so no image files
## need importing, and turned into a texture once per name and size, then reused.
extends RefCounted

## Size the icons are drawn at, pixels.
const SIZE := 20
## Stroke colour; buttons tint it with their own icon colours.
const STROKE := "#ffffff"
## The SVG wrapper; %s is the stroke colour, then the shapes.
const SVG := "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"%s\" stroke-width=\"1.8\" stroke-linecap=\"round\" stroke-linejoin=\"round\">%s</svg>"
## The shapes of every icon, by name.
const SHAPES := {
	# Views.
	"map": "<path d=\"M3 6l6-2 6 2 6-2v14l-6 2-6-2-6 2z\"/><path d=\"M9 4v14M15 6v14\"/>",
	"elevation": "<path d=\"M3 18l5-7 4 4 3-5 6 8\"/><path d=\"M3 21h18\"/>",
	"preview": "<path d=\"M12 3l8 4.5v9L12 21l-8-4.5v-9z\"/><path d=\"M4 7.5l8 4.5 8-4.5M12 12v9\"/>",
	"wheel": "<circle cx=\"12\" cy=\"12\" r=\"9\"/><circle cx=\"12\" cy=\"12\" r=\"2\"/><path d=\"M3.2 10.5C8 9.5 16 9.5 20.8 10.5M12 14v7M10.3 13.2L6 19M13.7 13.2L18 19\"/>",
	"layers": "<path d=\"M12 3l9 5-9 5-9-5z\"/><path d=\"M3 13l9 5 9-5\"/>",
	# Tools, in dock order.
	"track": "<rect x=\"3\" y=\"6\" width=\"18\" height=\"12\" rx=\"6\"/>",
	"photo": "<rect x=\"3\" y=\"5\" width=\"18\" height=\"14\" rx=\"2\"/><circle cx=\"9\" cy=\"10\" r=\"1.6\"/><path d=\"M21 16l-5-5-8 8\"/>",
	"elevation_tool": "<path d=\"M3 17l5-6 4 3 4-7 5 10\"/>",
	"profile": "<path d=\"M3 15c3-5 15-5 18 0\"/><path d=\"M3 18h18\"/>",
	"edges": "<path d=\"M3 7c6-3 12 3 18 0M3 17c6-3 12 3 18 0\"/><path d=\"M12 9v6\"/>",
	"kerbs": "<path d=\"M3 16h18M5 16l2-5M10 16l2-5M15 16l2-5M20 16l1-2.5\"/>",
	"areas": "<path d=\"M5 8c3-5 12-4 14 1s-3 10-8 9-9-5-6-10z\"/>",
	"terrain": "<circle cx=\"12\" cy=\"12\" r=\"8\" stroke-dasharray=\"3 2\"/><circle cx=\"12\" cy=\"12\" r=\"2\"/>",
	"walls": "<rect x=\"3\" y=\"6\" width=\"18\" height=\"12\"/><path d=\"M3 12h18M9 6v6M15 12v6\"/>",
	"trees": "<path d=\"M8 20v-4M16 20v-6\"/><path d=\"M8 16a4 4 0 0 1-4-4c0-3 2-6 4-8 2 2 4 5 4 8a4 4 0 0 1-4 4z\"/><circle cx=\"16\" cy=\"10\" r=\"4\"/>",
	"structures": "<path d=\"M3 20h18M5 20V9l7-5 7 5v11\"/><path d=\"M9 20v-6h6v6\"/>",
	"line": "<path d=\"M4 20C6 10 18 14 20 4\"/>",
	"grid": "<rect x=\"4\" y=\"4\" width=\"6\" height=\"4\"/><rect x=\"14\" y=\"8\" width=\"6\" height=\"4\"/><rect x=\"4\" y=\"12\" width=\"6\" height=\"4\"/><rect x=\"14\" y=\"16\" width=\"6\" height=\"4\"/>",
	"pit": "<path d=\"M3 18h18M5 18V9h14v9\"/><path d=\"M9 18v-5h6v5\"/>",
	"timing": "<circle cx=\"12\" cy=\"13\" r=\"7\"/><path d=\"M12 13V9M10 3h4M12 3v3\"/>",
	# Chrome.
	"pin": "<path d=\"M9 3h6l-1 6 4 4H6l4-4zM12 13v8\"/>",
	"close": "<path d=\"M6 6l12 12M18 6L6 18\"/>",
	"search": "<circle cx=\"11\" cy=\"11\" r=\"6\"/><path d=\"M20 20l-4.5-4.5\"/>",
}

## Textures already made, by "name@size", so each icon is rasterised once.
static var _cache := {}


## Whether an icon called `name` exists.
static func has(name: String) -> bool:
	return SHAPES.has(name)


## The SVG text of icon `name` (an empty drawing for an unknown name).
static func svg(name: String) -> String:
	return SVG % [STROKE, SHAPES.get(name, "")]


## The icon `name` as a texture `size` pixels square, made on first use and shared after.
static func texture(name: String, size := SIZE) -> Texture2D:
	var key := "%s@%d" % [name, size]
	if not _cache.has(key):
		var image := Image.new()
		image.load_svg_from_string(svg(name), float(size) / 24.0)
		_cache[key] = ImageTexture.create_from_image(image)
	return _cache[key]
