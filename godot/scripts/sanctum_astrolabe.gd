class_name SanctumAstrolabe
extends Control

## Spinning additive Slavic rune astrolabe behind the Marzanna portrait with orbiting starlight motes.

var accent_color: Color = Color(0.36, 0.88, 1.0)
var heat_ratio: float = 0.2
var cpu_mhz: int = 3200

var _angle: float = 0.0
var _rune_tex: Texture2D
var _mote_tex: Texture2D

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	if ResourceLoader.exists("res://assets/sprites/slavic_rune_ring.png"):
		_rune_tex = load("res://assets/sprites/slavic_rune_ring.png") as Texture2D
	if ResourceLoader.exists("res://assets/particles/star_07.png"):
		_mote_tex = load("res://assets/particles/star_07.png") as Texture2D

func set_state(col: Color, heat: float, mhz: int) -> void:
	accent_color = col
	heat_ratio = clampf(heat, 0.0, 1.0)
	cpu_mhz = mhz

func _process(delta: float) -> void:
	var speed := 0.22 + heat_ratio * 0.95
	_angle += delta * speed
	if visible:
		queue_redraw()

func _draw() -> void:
	var center := size * 0.5
	var radius := minf(size.x, size.y) * 0.48
	if radius < 16.0:
		return

	if _rune_tex:
		var glow_col := Color(accent_color.r * 1.15, accent_color.g * 1.15, accent_color.b * 1.15, 0.72 + heat_ratio * 0.25)
		var r1 := Vector2(radius, radius)
		draw_set_transform(center, _angle, Vector2.ONE)
		draw_texture_rect(_rune_tex, Rect2(-r1, r1 * 2.0), false, glow_col)
		var r2 := Vector2(radius * 0.76, radius * 0.76)
		draw_set_transform(center, -_angle * 0.6, Vector2.ONE)
		draw_texture_rect(_rune_tex, Rect2(-r2, r2 * 2.0), false, Color(accent_color.r, accent_color.g, accent_color.b, 0.28))
		draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)

	# Orbiting starlight motes
	if _mote_tex:
		var ms := 16.0 + heat_ratio * 6.0
		var msz := Vector2(ms, ms)
		for i in range(6):
			var a := _angle * 1.6 + float(i) * (TAU / 6.0)
			var mp := center + Vector2(cos(a), sin(a)) * (radius * 0.92)
			draw_texture_rect(_mote_tex, Rect2(mp - msz * 0.5, msz), false, Color(accent_color.r * 1.3, accent_color.g * 1.3, accent_color.b * 1.3, 0.85))
