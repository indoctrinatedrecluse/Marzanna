class_name CoreHeatmap
extends Control

## Displays logical CPU cores as glowing Slavic frost-to-ember cells with live frequencies.

var core_loads: Array = []
var core_freqs: Array = []

func set_cores(loads: Array, freqs: Array = []) -> void:
	core_loads = loads
	core_freqs = freqs
	queue_redraw()

func _draw() -> void:
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.036, 0.055, 0.088, 0.85), true)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.24, 0.68, 0.88, 0.42), false, 1.2)

	var font := ThemeDB.fallback_font
	draw_string(font, Vector2(12, 22), "CORE TOPOLOGY MATRIX (%d LOGICAL CORES)" % core_loads.size(), HORIZONTAL_ALIGNMENT_LEFT, -1, 13, Color(0.75, 0.92, 1.0))

	if core_loads.is_empty():
		return

	var cols := clampi(int(ceil(sqrt(float(core_loads.size()) * 2.0))), 2, 16)
	var rows := int(ceil(float(core_loads.size()) / float(cols)))
	var pad := 10.0
	var top := 32.0
	var gap := 5.0
	var avail_w := size.x - pad * 2.0 - gap * float(cols - 1)
	var avail_h := size.y - top - pad - gap * float(rows - 1)
	var cell_w := maxf(24.0, avail_w / float(cols))
	var cell_h := maxf(22.0, avail_h / float(rows))

	for i in range(core_loads.size()):
		var c := i % cols
		var r := i / cols
		var rect := Rect2(
			pad + float(c) * (cell_w + gap),
			top + float(r) * (cell_h + gap),
			cell_w,
			cell_h
		)
		var pct := clampf(float(core_loads[i]), 0.0, 100.0)
		var t := pct / 100.0
		var fill_col: Color
		if t < 0.55:
			fill_col = Color(0.06, 0.14, 0.22).lerp(Color(0.18, 0.72, 0.92), t / 0.55)
		else:
			fill_col = Color(0.18, 0.72, 0.92).lerp(Color(0.95, 0.34, 0.18), (t - 0.55) / 0.45)

		draw_rect(rect, fill_col, true)
		draw_rect(rect, Color(0.55, 0.90, 1.0, 0.35), false, 1.0)

		var label := "C%d  %.0f%%" % [i, pct]
		if i < core_freqs.size() and int(core_freqs[i]) > 0 and cell_w >= 86.0:
			label += " %.1fG" % (float(core_freqs[i]) / 1000.0)
		draw_string(font, rect.position + Vector2(5, rect.size.y * 0.62), label, HORIZONTAL_ALIGNMENT_LEFT, int(cell_w - 6), 11, Color(0.94, 0.98, 1.0))
