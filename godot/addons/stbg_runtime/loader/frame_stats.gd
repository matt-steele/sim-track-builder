## Summarises frame times for the budget check (STBG-21). Loader layer: arithmetic on a list of
## milliseconds, no engine calls.
extends RefCounted

## Keys of a summary.
const KEY_FRAMES := "frames"
const KEY_MEAN_MS := "mean_ms"
const KEY_P95_MS := "p95_ms"
const KEY_WORST_MS := "worst_ms"
## The share of frames that must fit the budget: the slowest 5% are allowed to miss it.
const PERCENTILE := 0.95


## The frame count, mean, 95th percentile and worst of `samples_ms`; all zero when empty.
static func summarize(samples_ms: PackedFloat32Array) -> Dictionary:
	if samples_ms.is_empty():
		return {KEY_FRAMES: 0, KEY_MEAN_MS: 0.0, KEY_P95_MS: 0.0, KEY_WORST_MS: 0.0}
	# Sort a copy so the caller's ring buffer keeps its order.
	var sorted := samples_ms.duplicate()
	sorted.sort()
	var total := 0.0
	for sample in sorted:
		total += sample
	# The nearest-rank percentile: the smallest sample with PERCENTILE of frames at or below it.
	var rank := clampi(ceili(PERCENTILE * sorted.size()) - 1, 0, sorted.size() - 1)
	return {KEY_FRAMES: sorted.size(), KEY_MEAN_MS: total / sorted.size(), KEY_P95_MS: sorted[rank], KEY_WORST_MS: sorted[sorted.size() - 1]}


## A message when the 95th-percentile frame of `summary` is slower than `budget_ms`, else "".
static func overrun(summary: Dictionary, budget_ms: float) -> String:
	var p95: float = summary[KEY_P95_MS]
	if p95 <= budget_ms:
		return ""
	return "frame time: %.1f ms at the 95th percentile exceeds the %.1f ms budget" % [p95, budget_ms]
