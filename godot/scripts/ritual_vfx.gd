class_name RitualVfx
extends Control

## Multi-layered GPU particle snow/embers, CC0 Kenney textured shockwaves, and RPG floating combat text.

var blizzard_intensity: float = 0.2
var accent_color: Color = Color(0.38, 0.88, 1.0)

var _snow_gpu: GPUParticles2D
var _ember_gpu: GPUParticles2D
var _sprites: Array[Dictionary] = []
var _rings: Array[Dictionary] = []
var _float_texts: Array[Dictionary] = []
var _rng := RandomNumberGenerator.new()

var _tex_magic: Texture2D
var _tex_spark: Texture2D
var _tex_flare: Texture2D
var _tex_slash: Texture2D
var _tex_twirl: Texture2D
var _tex_fire: Texture2D
var _tex_circle: Texture2D
var _tex_star: Texture2D

func _ready() -> void:
	mouse_filter = Control.MOUSE_FILTER_IGNORE
	_rng.randomize()
	_load_particle_textures()
	_setup_gpu_emitters()

func _load_particle_textures() -> void:
	_tex_magic = _try_load("res://assets/particles/magic_04.png")
	_tex_spark = _try_load("res://assets/particles/spark_04.png")
	_tex_flare = _try_load("res://assets/particles/flare_01.png")
	_tex_slash = _try_load("res://assets/particles/slash_01.png")
	_tex_twirl = _try_load("res://assets/particles/twirl_02.png")
	_tex_fire = _try_load("res://assets/particles/fire_01.png")
	_tex_circle = _try_load("res://assets/particles/circle_05.png")
	_tex_star = _try_load("res://assets/particles/star_07.png")

func _try_load(path: String) -> Texture2D:
	if ResourceLoader.exists(path):
		return load(path) as Texture2D
	return null

func _setup_gpu_emitters() -> void:
	var add_mat := CanvasItemMaterial.new()
	add_mat.blend_mode = CanvasItemMaterial.BLEND_MODE_ADD

	# Ambient frost snow GPUParticles2D
	_snow_gpu = GPUParticles2D.new()
	_snow_gpu.amount = 110
	_snow_gpu.lifetime = 7.0
	_snow_gpu.preprocess = 3.0
	_snow_gpu.texture = _tex_star if _tex_star else _tex_magic
	_snow_gpu.material = add_mat
	var snow_pm := ParticleProcessMaterial.new()
	snow_pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	snow_pm.emission_box_extents = Vector3(900.0, 20.0, 0.0)
	snow_pm.direction = Vector3(-0.35, 1.0, 0.0)
	snow_pm.spread = 20.0
	snow_pm.initial_velocity_min = 45.0
	snow_pm.initial_velocity_max = 125.0
	snow_pm.gravity = Vector3(-18.0, 16.0, 0.0)
	snow_pm.scale_min = 0.04
	snow_pm.scale_max = 0.11
	snow_pm.color = Color(0.65, 0.92, 1.0, 0.35)
	_snow_gpu.process_material = snow_pm
	_snow_gpu.position = Vector2(720.0, -20.0)
	add_child(_snow_gpu)

	# Rising hearth embers during high system heat
	_ember_gpu = GPUParticles2D.new()
	_ember_gpu.amount = 48
	_ember_gpu.lifetime = 3.5
	_ember_gpu.texture = _tex_spark if _tex_spark else _tex_fire
	_ember_gpu.material = add_mat
	var emb_pm := ParticleProcessMaterial.new()
	emb_pm.emission_shape = ParticleProcessMaterial.EMISSION_SHAPE_BOX
	emb_pm.emission_box_extents = Vector3(820.0, 20.0, 0.0)
	emb_pm.direction = Vector3(0.0, -1.0, 0.0)
	emb_pm.spread = 28.0
	emb_pm.initial_velocity_min = 60.0
	emb_pm.initial_velocity_max = 150.0
	emb_pm.gravity = Vector3(14.0, -25.0, 0.0)
	emb_pm.scale_min = 0.04
	emb_pm.scale_max = 0.10
	emb_pm.color = Color(1.0, 0.45, 0.18, 0.55)
	_ember_gpu.process_material = emb_pm
	_ember_gpu.position = Vector2(720.0, 900.0)
	_ember_gpu.emitting = false
	add_child(_ember_gpu)

func set_environment(intensity: float, col: Color) -> void:
	blizzard_intensity = intensity
	accent_color = col
	if _snow_gpu:
		_snow_gpu.speed_scale = 0.75 + blizzard_intensity * 2.4
		var pm := _snow_gpu.process_material as ParticleProcessMaterial
		if pm:
			pm.color = Color(col.r, col.g, col.b, lerpf(0.22, 0.55, blizzard_intensity))
			pm.gravity = Vector3(-40.0 * blizzard_intensity, 18.0, 0.0)
	if _ember_gpu:
		_ember_gpu.emitting = blizzard_intensity >= 0.48
		_ember_gpu.speed_scale = 0.8 + blizzard_intensity * 1.4
		_ember_gpu.position = Vector2(maxf(size.x * 0.5, 640.0), maxf(size.y + 10.0, 880.0))

func spawn_floating_text(origin: Vector2, text: String, col: Color = Color(0.55, 0.96, 1.0)) -> void:
	_float_texts.append({
		"pos": origin + Vector2(_rng.randf_range(-24.0, 24.0), -12.0),
		"vel": Vector2(_rng.randf_range(-18.0, 18.0), -68.0),
		"text": text,
		"col": col,
		"life": 1.35,
		"max_life": 1.35,
		"scale": 1.35,
	})

func spawn_exorcise_burst(origin: Vector2, label: String = "EXORCISED!") -> void:
	_rings.append({"pos": origin, "r": 10.0, "max_r": 165.0, "life": 0.52, "max_life": 0.52, "col": Color(1.3, 0.45, 0.20)})
	_rings.append({"pos": origin, "r": 4.0, "max_r": 110.0, "life": 0.36, "max_life": 0.36, "col": Color(0.55, 1.1, 1.35)})
	_spawn_sprite_burst(origin, _tex_slash if _tex_slash else _tex_flare, 4, Color(1.4, 0.55, 0.25), 0.16, 0.34, 180.0)
	_spawn_sprite_burst(origin, _tex_spark if _tex_spark else _tex_star, 20, Color(1.3, 0.55, 0.20), 0.05, 0.14, 380.0)
	_spawn_sprite_burst(origin, _tex_magic if _tex_magic else _tex_star, 14, Color(0.55, 1.15, 1.45), 0.06, 0.15, 290.0)
	spawn_floating_text(origin, label, Color(1.0, 0.55, 0.28))

func spawn_freeze_burst(origin: Vector2, label: String = "FROZEN!") -> void:
	_rings.append({"pos": origin, "r": 8.0, "max_r": 130.0, "life": 0.45, "max_life": 0.45, "col": Color(0.45, 1.15, 1.4)})
	_spawn_sprite_burst(origin, _tex_twirl if _tex_twirl else _tex_circle, 2, Color(0.5, 1.1, 1.4), 0.18, 0.28, 40.0)
	_spawn_sprite_burst(origin, _tex_star if _tex_star else _tex_magic, 18, Color(0.55, 1.15, 1.45), 0.05, 0.13, 240.0)
	spawn_floating_text(origin, label, Color(0.45, 0.94, 1.0))

func spawn_blessing_halo(origin: Vector2, label: String = "+5 ISKRY") -> void:
	_rings.append({"pos": origin, "r": 14.0, "max_r": 190.0, "life": 0.72, "max_life": 0.72, "col": Color(0.55, 1.25, 1.1)})
	_spawn_sprite_burst(origin, _tex_flare if _tex_flare else _tex_circle, 2, Color(0.65, 1.2, 1.35), 0.22, 0.36, 30.0)
	_spawn_sprite_burst(origin, _tex_magic if _tex_magic else _tex_star, 16, Color(0.55, 1.2, 1.1), 0.06, 0.14, 210.0)
	spawn_floating_text(origin, label, Color(0.55, 1.0, 0.85))

func spawn_purge_wave(origin: Vector2, label: String = "PURGE WAVE!") -> void:
	_rings.append({"pos": origin, "r": 20.0, "max_r": 520.0, "life": 0.85, "max_life": 0.85, "col": Color(0.45, 1.15, 1.45)})
	_rings.append({"pos": origin, "r": 10.0, "max_r": 360.0, "life": 0.65, "max_life": 0.65, "col": Color(0.85, 1.25, 1.45)})
	_spawn_sprite_burst(origin, _tex_spark if _tex_spark else _tex_star, 28, Color(0.55, 1.15, 1.45), 0.06, 0.16, 460.0)
	spawn_floating_text(origin, label, Color(0.55, 0.96, 1.0))

func spawn_level_up(origin: Vector2, title: String) -> void:
	_rings.append({"pos": origin, "r": 18.0, "max_r": 420.0, "life": 0.95, "max_life": 0.95, "col": Color(1.25, 0.95, 0.38)})
	_spawn_sprite_burst(origin, _tex_star if _tex_star else _tex_flare, 34, Color(1.25, 0.95, 0.40), 0.06, 0.18, 420.0)
	spawn_floating_text(origin, "ASCENDED: " + title, Color(1.0, 0.86, 0.38))

func _spawn_sprite_burst(origin: Vector2, tex: Texture2D, count: int, col: Color, s_min: float, s_max: float, speed_max: float) -> void:
	if tex == null:
		return
	for i in range(count):
		var ang := _rng.randf_range(0.0, TAU)
		var spd := _rng.randf_range(speed_max * 0.25, speed_max)
		_sprites.append({
			"tex": tex,
			"pos": origin,
			"vel": Vector2(cos(ang), sin(ang)) * spd,
			"rot": _rng.randf_range(0.0, TAU),
			"spin": _rng.randf_range(-5.0, 5.0),
			"scale": _rng.randf_range(s_min, s_max),
			"col": col,
			"life": _rng.randf_range(0.45, 0.82),
			"max_life": 0.82,
		})

func _process(delta: float) -> void:
	if _snow_gpu:
		_snow_gpu.position = Vector2(maxf(size.x * 0.5, 640.0), -20.0)

	var alive_s: Array[Dictionary] = []
	for s in _sprites:
		s["life"] = float(s["life"]) - delta
		if float(s["life"]) > 0.0:
			s["pos"] = (s["pos"] as Vector2) + (s["vel"] as Vector2) * delta
			s["vel"] = (s["vel"] as Vector2) * 0.93
			s["rot"] = float(s["rot"]) + float(s["spin"]) * delta
			alive_s.append(s)
	_sprites = alive_s

	var alive_r: Array[Dictionary] = []
	for ring in _rings:
		ring["life"] = float(ring["life"]) - delta
		if float(ring["life"]) > 0.0:
			var t := 1.0 - float(ring["life"]) / float(ring["max_life"])
			ring["r"] = lerpf(8.0, float(ring["max_r"]), 1.0 - pow(1.0 - t, 2.0))
			alive_r.append(ring)
	_rings = alive_r

	var alive_f: Array[Dictionary] = []
	for ft in _float_texts:
		ft["life"] = float(ft["life"]) - delta
		if float(ft["life"]) > 0.0:
			ft["pos"] = (ft["pos"] as Vector2) + (ft["vel"] as Vector2) * delta
			ft["vel"] = (ft["vel"] as Vector2) * 0.95
			ft["scale"] = lerpf(float(ft["scale"]), 1.0, delta * 9.0)
			alive_f.append(ft)
	_float_texts = alive_f

	if not _sprites.is_empty() or not _rings.is_empty() or not _float_texts.is_empty():
		queue_redraw()
	else:
		# Clear frame once after last burst finishes
		queue_redraw()

func _draw() -> void:
	for ring in _rings:
		var alpha := clampf(float(ring["life"]) / float(ring["max_life"]), 0.0, 1.0)
		var col: Color = ring["col"]
		col.a = alpha * 0.85
		draw_arc(ring["pos"] as Vector2, float(ring["r"]), 0.0, TAU, 48, col, 2.6, true)

	for s in _sprites:
		var tex: Texture2D = s["tex"]
		var alpha := clampf(float(s["life"]) / float(s["max_life"]), 0.0, 1.0)
		var col: Color = s["col"]
		col.a = alpha
		var pos: Vector2 = s["pos"]
		var sc: float = float(s["scale"]) * (0.45 + 0.55 * alpha)
		var sz := tex.get_size() * sc
		draw_set_transform(pos, float(s["rot"]), Vector2.ONE)
		draw_texture_rect(tex, Rect2(-sz * 0.5, sz), false, col)
	draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)

	var font := ThemeDB.fallback_font
	for ft in _float_texts:
		var alpha := clampf(float(ft["life"]) / float(ft["max_life"]), 0.0, 1.0)
		var col: Color = ft["col"]
		col.a = alpha
		var shadow := Color(0.02, 0.04, 0.08, alpha * 0.9)
		var fsize := int(16.0 * float(ft["scale"]))
		var pos: Vector2 = ft["pos"]
		draw_string(font, pos + Vector2(2, 2), str(ft["text"]), HORIZONTAL_ALIGNMENT_CENTER, 280, fsize, shadow)
		draw_string(font, pos, str(ft["text"]), HORIZONTAL_ALIGNMENT_CENTER, 280, fsize, col)
