## Compares two pictures with a tolerance, and draws where they differ. Pure image logic
## with no engine state, so it runs the same under CI and in unit tests.
extends RefCounted


## Compares `actual` with `golden`. A pixel is bad when any colour channel is further apart
## than `channel_tolerance` (0-255). The result is `{ok, reason, bad_fraction, max_delta}`:
## `ok` is false for a size mismatch or when more than `max_bad_fraction` of pixels are bad.
static func compare(actual: Image, golden: Image, channel_tolerance: int, max_bad_fraction: float) -> Dictionary:
	if actual.get_size() != golden.get_size():
		return {"ok": false, "reason": "size %s vs golden %s" % [actual.get_size(), golden.get_size()], "bad_fraction": 1.0, "max_delta": 255}
	var stats := _scan(_rgba(actual), _rgba(golden), channel_tolerance)
	var pixels := actual.get_width() * actual.get_height()
	var fraction: float = float(stats["bad"]) / maxf(pixels, 1)
	var ok := fraction <= max_bad_fraction
	var reason := "" if ok else "%.3f%% of pixels differ (limit %.3f%%)" % [fraction * 100.0, max_bad_fraction * 100.0]
	return {"ok": ok, "reason": reason, "bad_fraction": fraction, "max_delta": stats["max_delta"]}


## An image as raw RGBA8 bytes, whatever its format.
static func _rgba(image: Image) -> PackedByteArray:
	var copy: Image = image.duplicate()
	copy.convert(Image.FORMAT_RGBA8)
	return copy.get_data()


## Counts pixels whose largest channel difference exceeds `tolerance`, and the largest difference seen.
static func _scan(a: PackedByteArray, b: PackedByteArray, tolerance: int) -> Dictionary:
	var bad := 0
	var max_delta := 0
	# Four bytes per pixel; alpha is ignored (renders are opaque).
	for i in range(0, a.size(), 4):
		var delta := maxi(maxi(absi(a[i] - b[i]), absi(a[i + 1] - b[i + 1])), absi(a[i + 2] - b[i + 2]))
		max_delta = maxi(max_delta, delta)
		if delta > tolerance:
			bad += 1
	return {"bad": bad, "max_delta": max_delta}


## A picture for people: the actual image dimmed, with differing pixels in solid red.
static func diff_image(actual: Image, golden: Image, channel_tolerance: int) -> Image:
	var size := actual.get_size()
	var out := Image.create(size.x, size.y, false, Image.FORMAT_RGBA8)
	# A size mismatch cannot be compared pixel by pixel: show the actual picture in red.
	var comparable := size == golden.get_size()
	var a := _rgba(actual)
	var b := _rgba(golden) if comparable else a
	var data := PackedByteArray()
	data.resize(a.size())
	for i in range(0, a.size(), 4):
		var delta := maxi(maxi(absi(a[i] - b[i]), absi(a[i + 1] - b[i + 1])), absi(a[i + 2] - b[i + 2]))
		var bad := delta > channel_tolerance or not comparable
		# Differing pixels red; the rest a quarter-strength copy of the actual picture.
		data[i] = 255 if bad else a[i] / 4
		data[i + 1] = 0 if bad else a[i + 1] / 4
		data[i + 2] = 0 if bad else a[i + 2] / 4
		data[i + 3] = 255
	out.set_data(size.x, size.y, false, Image.FORMAT_RGBA8, data)
	return out
