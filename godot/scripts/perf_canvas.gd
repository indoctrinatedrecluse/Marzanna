class_name PerfCanvas
extends Control

## High-FPS glowing telemetry graph with area fill, threshold wards, hover crosshair, and dual-stream support.

enum MetricMode { CPU, MEMORY, GPU, DISK, NETWORK }

var mode: MetricMode = MetricMode.CPU
var samples: Array = []
var primary_color: Color = Color(0.36, 0.86, 0.98, 1.0)
var secondary_color: Color = Color(0.96, 0.42, 0.22, 1.0)
var title_text: String = "CPU Utilization"
var subtitle_text: String = "Last 60s"

var _pulse_phase: float = 0.0
var _hover_pos: Vector2 = Vector2(-1, -1)
var _is_hovered: bool = false

func _ready() -> void:
	mouse_entered.connect(func() -> void: _is_hovered = true)
	mouse_exited.connect(func() -> void: _is_hovered = false)

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseMotion:
		_hover_pos = event.position

func set_data(new_mode: MetricMode, history: Array, title: String, subtitle: String) -> void:
	mode = new_mode
	samples = history
	title_text = title
	subtitle_text = subtitle
	queue_redraw()

func _process(delta: float) -> void:
	_pulse_phase += delta * 3.2
	if visible:
		queue_redraw()

func _draw() -> void:
	var w := size.x
	var h := size.y
	if w < 40.0 or h < 40.0:
		return

	var pad_l := 58.0
	var pad_r := 18.0
	var pad_t := 46.0
	var pad_b := 26.0
	var plot := Rect2(pad_l, pad_t, w - pad_l - pad_r, h - pad_t - pad_b)

	# Obsidian panel & border
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.036, 0.055, 0.088, 0.88), true)
	draw_rect(Rect2(Vector2.ZERO, size), Color(0.24, 0.68, 0.88, 0.48), false, 1.5)

	var font := ThemeDB.fallback_font
	draw_string(font, Vector2(16, 26), title_text, HORIZONTAL_ALIGNMENT_LEFT, -1, 16, Color(0.84, 0.95, 1.0))
	draw_string(font, Vector2(w - 230, 26), subtitle_text, HORIZONTAL_ALIGNMENT_RIGHT, 214, 13, Color(0.55, 0.74, 0.88))

	# Grid lines
	for step in range(5):
		var frac := float(step) / 4.0
		var gy := plot.position.y + plot.size.y * (1.0 - frac)
		var grid_col := Color(0.16, 0.30, 0.42, 0.35)
		draw_line(Vector2(plot.position.x, gy), Vector2(plot.end.x, gy), grid_col, 1.0)

	# 80% Wrath threshold ward line for % modes
	if mode == MetricMode.CPU or mode == MetricMode.MEMORY or mode == MetricMode.GPU:
		var ward_y := plot.position.y + plot.size.y * 0.20
		draw_dashed_line(
			Vector2(plot.position.x, ward_y),
			Vector2(plot.end.x, ward_y),
			Color(0.95, 0.36, 0.20, 0.45),
			1.2,
			6.0
		)
		draw_string(font, Vector2(plot.position.x + 6, ward_y - 5), "WRATH WARD (80%)", HORIZONTAL_ALIGNMENT_LEFT, -1, 11, Color(0.95, 0.46, 0.30, 0.75))

	if samples.size() < 2:
		draw_string(font, plot.position + Vector2(16, plot.size.y * 0.5), "Gathering telemetry samples from marzanna-daemon...", HORIZONTAL_ALIGNMENT_LEFT, -1, 14, Color(0.58, 0.75, 0.88))
		return

	var primary_vals := PackedFloat32Array()
	var secondary_vals := PackedFloat32Array()
	var max_scale: float = 100.0
	var unit_suffix: String = "%"

	for s in samples:
		match mode:
			MetricMode.CPU:
				primary_vals.append(clampf(float(s.get("cpu_total_percent", 0.0)), 0.0, 100.0))
			MetricMode.MEMORY:
				var used := float(s.get("mem_used_bytes", 0))
				var total := maxf(float(s.get("mem_total_bytes", 1)), 1.0)
				primary_vals.append(clampf((used / total) * 100.0, 0.0, 100.0))
				var cu := float(s.get("commit_used_bytes", 0))
				var cl := maxf(float(s.get("commit_limit_bytes", 1)), 1.0)
				secondary_vals.append(clampf((cu / cl) * 100.0, 0.0, 100.0))
			MetricMode.GPU:
				var gpus: Array = s.get("gpus", [])
				var g_pct: float = 0.0
				var g_vram: float = 0.0
				if gpus.size() > 0:
					if gpus[0].get("utilization_percent", null) != null:
						g_pct = float(gpus[0].get("utilization_percent", 0.0))
					var vu = gpus[0].get("memory_used_bytes", null)
					var vt = gpus[0].get("memory_total_bytes", null)
					if vu != null and vt != null and float(vt) > 0.0:
						g_vram = (float(vu) / float(vt)) * 100.0
				primary_vals.append(clampf(g_pct, 0.0, 100.0))
				secondary_vals.append(clampf(g_vram, 0.0, 100.0))
			MetricMode.DISK:
				var rd := float(s.get("disk_read_bytes_per_sec", 0)) / 1048576.0
				var wr := float(s.get("disk_write_bytes_per_sec", 0)) / 1048576.0
				primary_vals.append(rd)
				secondary_vals.append(wr)
				unit_suffix = " MiB/s"
			MetricMode.NETWORK:
				var rx := float(s.get("net_rx_bytes_per_sec", 0)) / 1024.0
				var tx := float(s.get("net_tx_bytes_per_sec", 0)) / 1024.0
				primary_vals.append(rx)
				secondary_vals.append(tx)
				unit_suffix = " KiB/s"

	if mode == MetricMode.DISK or mode == MetricMode.NETWORK:
		max_scale = 10.0
		for v in primary_vals:
			max_scale = maxf(max_scale, v * 1.2)
		for v in secondary_vals:
			max_scale = maxf(max_scale, v * 1.2)

	# Y-axis labels
	for step in range(5):
		var frac := float(step) / 4.0
		var gy := plot.position.y + plot.size.y * (1.0 - frac)
		var label_val := max_scale * frac
		var txt := "%.0f%s" % [label_val, unit_suffix]
		draw_string(font, Vector2(6, gy + 4), txt, HORIZONTAL_ALIGNMENT_LEFT, int(pad_l - 8), 11, Color(0.55, 0.72, 0.86))

	# Draw secondary series first (if present)
	if secondary_vals.size() == primary_vals.size():
		_draw_series(plot, secondary_vals, max_scale, secondary_color, false)

	# Draw primary series with luminous fill
	_draw_series(plot, primary_vals, max_scale, primary_color, true)

	# Hover crosshair & exact readout
	if _is_hovered and plot.has_point(_hover_pos):
		var t := clampf((_hover_pos.x - plot.position.x) / maxf(plot.size.x, 1.0), 0.0, 1.0)
		var idx := clampi(int(round(t * float(primary_vals.size() - 1))), 0, primary_vals.size() - 1)
		var hx := plot.position.x + (float(idx) / float(primary_vals.size() - 1)) * plot.size.x
		draw_line(Vector2(hx, plot.position.y), Vector2(hx, plot.end.y), Color(0.85, 0.95, 1.0, 0.35), 1.0)

		var p_val := primary_vals[idx]
		var ago := primary_vals.size() - 1 - idx
		var tip := "-%ds: %.1f%s" % [ago, p_val, unit_suffix]
		if secondary_vals.size() == primary_vals.size():
			tip += " | %.1f%s" % [secondary_vals[idx], unit_suffix]
		var box_x := clampf(hx + 10.0, plot.position.x, plot.end.x - 190.0)
		var box_rect := Rect2(box_x, plot.position.y + 6.0, 185.0, 24.0)
		draw_rect(box_rect, Color(0.04, 0.07, 0.12, 0.92), true)
		draw_rect(box_rect, Color(0.38, 0.86, 0.98, 0.65), false, 1.0)
		draw_string(font, box_rect.position + Vector2(8, 16), tip, HORIZONTAL_ALIGNMENT_LEFT, 170, 12, Color(0.92, 0.98, 1.0))

func _draw_series(plot: Rect2, vals: PackedFloat32Array, max_scale: float, col: Color, draw_head_beacon: bool) -> void:
	var n := vals.size()
	if n < 2:
		return

	var line_pts := PackedVector2Array()
	var poly_pts := PackedVector2Array()
	var poly_cols := PackedColorArray()

	poly_pts.append(Vector2(plot.position.x, plot.end.y))
	poly_cols.append(Color(col.r, col.g, col.b, 0.02))

	for i in range(n):
		var t := float(i) / float(n - 1)
		var norm := clampf(vals[i] / max_scale, 0.0, 1.0)
		var x := plot.position.x + t * plot.size.x
		var y := plot.end.y - norm * plot.size.y
		var pt := Vector2(x, y)
		line_pts.append(pt)
		poly_pts.append(pt)
		poly_cols.append(Color(col.r, col.g, col.b, lerpf(0.08, 0.30, norm)))

	poly_pts.append(Vector2(plot.end.x, plot.end.y))
	poly_cols.append(Color(col.r, col.g, col.b, 0.02))

	draw_polygon(poly_pts, poly_cols)
	draw_polyline(line_pts, Color(col.r, col.g, col.b, 0.25), 5.5, true)
	draw_polyline(line_pts, col, 2.2, true)

	if draw_head_beacon:
		var head := line_pts[n - 1]
		var pulse := 5.0 + sin(_pulse_phase) * 2.0
		draw_circle(head, pulse + 3.0, Color(col.r, col.g, col.b, 0.25))
		draw_circle(head, 4.0, Color(0.92, 0.99, 1.0, 1.0))
