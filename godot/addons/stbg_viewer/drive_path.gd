## The driver's-camera benchmark's maths (STBG-23): a smooth path along the racing line, the
## fixed bookmarks every review compares, and the frame-rate figures it reports. Engine-free:
## plain vectors and numbers, no scene types.
extends RefCounted

## Driver eye height above the line, metres (matches the viewer's start view).
const EYE_HEIGHT_M := 1.2
## The camera looks at the line this far ahead, metres: far enough that the view turns smoothly.
const LOOK_AHEAD_M := 30.0
## The view tilts toward the look-ahead point's height by this share (full tilt nods on crests).
const PITCH_FOLLOW := 0.5
## Bookmarks: fractions of the line, the eye height and look distance of the reviewer's shots.
const BOOKMARK_FRACTIONS := [0.0, 0.2, 0.4, 0.6]
const BOOKMARK_EYE_M := 1.3
const BOOKMARK_LOOK_M := 50.0
## Share of the slowest frames whose mean gives the "1% low" frame rate.
const LOW_SHARE := 0.01
## Microseconds in a second and milliseconds in a second.
const US_PER_S := 1000000.0
const MS_PER_S := 1000.0


## The racing line's sample positions as `Vector3`s, from manifest `samples`.
static func points(samples: Array) -> PackedVector3Array:
	var result := PackedVector3Array()
	for sample: Dictionary in samples:
		var at: Array = sample["position"]
		result.append(Vector3(at[0], at[1], at[2]))
	return result


## Cumulative distance in metres at each point (the first is 0).
static func distances(line: PackedVector3Array) -> PackedFloat32Array:
	var result := PackedFloat32Array()
	var total := 0.0
	for index in line.size():
		if index > 0:
			total += line[index - 1].distance_to(line[index])
		result.append(total)
	return result


## The point `metres` along the line (wrapping round a lap), interpolated between samples.
static func point_at(line: PackedVector3Array, cumulative: PackedFloat32Array, metres: float) -> Vector3:
	if line.size() < 2:
		return line[0] if line.size() == 1 else Vector3.ZERO
	var length := cumulative[cumulative.size() - 1]
	var d := fposmod(metres, length) if length > 0.0 else 0.0
	# Binary search for the segment that holds d.
	var index := cumulative.bsearch(d, true)
	index = clampi(index, 1, line.size() - 1)
	var span := cumulative[index] - cumulative[index - 1]
	var t := (d - cumulative[index - 1]) / span if span > 0.0 else 0.0
	return line[index - 1].lerp(line[index], t)


## The driving pose `metres` along the line: `{"eye": Vector3, "target": Vector3}`.
static func drive_pose(line: PackedVector3Array, cumulative: PackedFloat32Array, metres: float) -> Dictionary:
	var eye := point_at(line, cumulative, metres) + Vector3.UP * EYE_HEIGHT_M
	var ahead := point_at(line, cumulative, metres + LOOK_AHEAD_M) + Vector3.UP * EYE_HEIGHT_M
	var target := Vector3(ahead.x, eye.y + (ahead.y - eye.y) * PITCH_FOLLOW, ahead.z)
	return {"eye": eye, "target": target}


## The fixed bookmarks: `[{"name": String, "eye": Vector3, "target": Vector3}]` from manifest
## `samples` (each has `position` and `forward`).
static func bookmarks(samples: Array) -> Array[Dictionary]:
	var marks: Array[Dictionary] = []
	if samples.is_empty():
		return marks
	for fraction: float in BOOKMARK_FRACTIONS:
		var sample: Dictionary = samples[int(fraction * (samples.size() - 1))]
		var at: Array = sample["position"]
		var ahead: Array = sample["forward"]
		var eye := Vector3(at[0], at[1] + BOOKMARK_EYE_M, at[2])
		var forward := Vector3(ahead[0], ahead[1], ahead[2])
		marks.append({"name": "line_%02d" % roundi(fraction * 100.0), "eye": eye, "target": eye + forward * BOOKMARK_LOOK_M})
	return marks


## Frame-rate figures from frame times in seconds: average fps, 1% low fps (mean of the slowest
## 1%), median frame in ms and the frame count. All zero when empty.
static func frame_stats(times_s: PackedFloat32Array) -> Dictionary:
	if times_s.is_empty():
		return {"avg_fps": 0.0, "low1_fps": 0.0, "p50_ms": 0.0, "frames": 0}
	var sorted := times_s.duplicate()
	sorted.sort()
	var total := 0.0
	for t in sorted:
		total += t
	var worst := maxi(1, int(sorted.size() * LOW_SHARE))
	var worst_total := 0.0
	for index in worst:
		worst_total += sorted[sorted.size() - 1 - index]
	return {
		"avg_fps": sorted.size() / total if total > 0.0 else 0.0,
		"low1_fps": worst / worst_total if worst_total > 0.0 else 0.0,
		"p50_ms": sorted[sorted.size() / 2] * MS_PER_S,
		"frames": sorted.size(),
	}


## The value at `share` (0 to 1) of the sorted `values` (nearest rank); 0 when empty.
static func percentile(values: PackedFloat32Array, share: float) -> float:
	if values.is_empty():
		return 0.0
	var sorted := values.duplicate()
	sorted.sort()
	return sorted[clampi(int(share * sorted.size()), 0, sorted.size() - 1)]
