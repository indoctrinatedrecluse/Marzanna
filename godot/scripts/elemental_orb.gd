class_name ElementalOrb
extends Control

## Animated RPG Arcane Orb / Radial Rune Gauge representing live hardware telemetry.

signal orb_selected(mode_idx: int)

@export var mode_idx: int = 0
@export var title_text: String = "CPU"
@export var subtitle_text: String = "Biegun Zimna"
@export var base_color: Color = Color(0.36, 0.88, 1.0)

var value_text: String = "0.0%"
var fill_ratio: float = 0.0
var is_selected: bool = false

var _display_ratio: float = 0.0
var _phase: float = 0.0
var _hovered: bool = false

func _ready() -> void:
	custom_minimum_size = Vector2(0, 62)
	mouse_default_cursor_shape = Control.CURSOR_POINTING_HAND
	mouse_entered.connect(func() -> void: _hovered = true)
	mouse_exited.connect(func() -> void: _hovered = false)

func _gui_input(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.pressed and event.button_index == MOUSE_BUTTON_LEFT:
		orb_selected.emit(mode_idx)

func set_reading(ratio: float, val_str: String, selected: bool, accent: Color) -> void:
	fill_ratio = clampf(ratio, 0.0, 1.0)
	value_text = val_str
	is_selected = selected
	base_color = accent

func _process(delta: float) -> void:
	_display_ratio = lerpf(_display_ratio, fill_ratio, clampf(delta * 6.0, 0.0, 1.0))
	var spin_mult := 1.0 + _display_ratio * 2.5 + (1.2 if is_selected else 0.0)
	_phase += delta * spin_mult
	if visible:
		queue_redraw()

func _draw() -> void:
	var w := size.x
	var h := size.y
	if w < 60.0 or h < 40.0:
		return

	var col := base_color
	if _display_ratio > 0.82:
		col = col.lerp(Color(1.25, 0.36, 0.18), (_display_ratio - 0.82) / 0.18)

	var bg := Color(0.048, 0.075, 0.125, 0.94) if is_selected else Color(0.036, 0.055, 0.092, 0.84)
	if _hovered:
		bg = bg.lightened(0.06)

	var border_col := Color(col.r * 1.15, col.g * 1.15, col.b * 1.15, 0.95) if is_selected else Color(col.r, col.g, col.b, 0.38)
	draw_rect(Rect2(Vector2.ZERO, size), bg, true)
	draw_rect(Rect2(Vector2.ZERO, size), border_col, false, 1.8 if is_selected else 1.0)

	# Arcane Orb on left
	var orb_r := minf(h * 0.38, 22.0)
	var center := Vector2(orb_r + 14.0, h * 0.5)

	# Dark inner well
	draw_circle(center, orb_r, Color(0.02, 0.032, 0.055, 1.0))

	# Liquid wave inside orb (strictly non-degenerate interior polygon)
	if _display_ratio > 0.04:
		var water_top := center.y + orb_r - (orb_r * 2.0 * _display_ratio)
		var wave_pts := PackedVector2Array()
		var steps := 16
		var inner_r := orb_r * 0.94
		for i in range(steps + 1):
			var lx := -inner_r + (2.0 * inner_r * float(i) / float(steps))
			var max_dy := sqrt(maxf(orb_r * orb_r - lx * lx, 1.0))
			var wave_y := sin(lx * 0.25 + _phase * 2.2) * 2.0
			var bot_y := center.y + max_dy
			var py := clampf(water_top + wave_y, center.y - max_dy + 0.5, bot_y - 1.0)
			wave_pts.append(Vector2(center.x + lx, py))
		for i in range(steps, -1, -1):
			var lx := -inner_r + (2.0 * inner_r * float(i) / float(steps))
			var max_dy := sqrt(maxf(orb_r * orb_r - lx * lx, 1.0))
			wave_pts.append(Vector2(center.x + lx, center.y + max_dy))
		if wave_pts.size() >= 6:
			draw_colored_polygon(wave_pts, Color(col.r, col.g, col.b, 0.45))

	# Outer luminous progress arc
	draw_arc(center, orb_r, 0.0, TAU, 32, Color(col.r, col.g, col.b, 0.22), 2.0, true)
	var end_ang := -PI * 0.5 + TAU * maxf(_display_ratio, 0.02)
	draw_arc(center, orb_r, -PI * 0.5, end_ang, 32, Color(col.r * 1.2, col.g * 1.2, col.b * 1.2, 0.95), 2.6, true)

	# Rotating rune segments outside orb
	var outer_r := orb_r + 4.5
	for seg in range(4):
		var a0 := _phase * 0.7 + float(seg) * (TAU / 4.0)
		draw_arc(center, outer_r, a0, a0 + 0.55, 10, Color(col.r, col.g, col.b, 0.65 if is_selected else 0.30), 1.4, true)

	# Readouts on right
	var font := ThemeDB.fallback_font
	var tx := center.x + orb_r + 14.0
	var tw := w - tx - 8.0
	draw_string(font, Vector2(tx, 21.0), "%s • %s" % [title_text, subtitle_text], HORIZONTAL_ALIGNMENT_LEFT, int(tw), 12, Color(0.72, 0.88, 0.98))
	draw_string(font, Vector2(tx, 43.0), value_text, HORIZONTAL_ALIGNMENT_LEFT, int(tw), 14, Color(0.95, 0.99, 1.0))
