class_name SoundForge
extends Node

## Procedural dark-fantasy audio synthesizer (zero external audio files required).

const MIX_RATE := 22050

var _ambient_player: AudioStreamPlayer
var _sfx_players: Array[AudioStreamPlayer] = []
var _sfx_cursor: int = 0

var _sfx_exorcise: AudioStreamWAV
var _sfx_freeze: AudioStreamWAV
var _sfx_thaw: AudioStreamWAV
var _sfx_tab: AudioStreamWAV
var _sfx_alert: AudioStreamWAV
var _sfx_level_up: AudioStreamWAV
var _sfx_purge_wave: AudioStreamWAV

var muted: bool = false

func _ready() -> void:
	_ambient_player = AudioStreamPlayer.new()
	_ambient_player.volume_db = -23.0
	add_child(_ambient_player)

	for i in range(6):
		var p := AudioStreamPlayer.new()
		p.volume_db = -10.0
		add_child(p)
		_sfx_players.append(p)

	_ambient_player.stream = _build_winter_ambient(3.0)
	_sfx_exorcise = _build_exorcise_sfx()
	_sfx_freeze = _build_freeze_sfx()
	_sfx_thaw = _build_thaw_sfx()
	_sfx_tab = _build_tab_sfx()
	_sfx_alert = _build_alert_sfx()
	_sfx_level_up = _build_level_up_sfx()
	_sfx_purge_wave = _build_purge_wave_sfx()

	_ambient_player.play()

func set_muted(is_muted: bool) -> void:
	muted = is_muted
	_ambient_player.stream_paused = muted

func set_blizzard_intensity(ratio: float) -> void:
	if muted:
		return
	var clamped := clampf(ratio, 0.0, 1.0)
	_ambient_player.volume_db = lerpf(-26.0, -14.0, clamped)
	_ambient_player.pitch_scale = lerpf(0.88, 1.18, clamped)

func play_exorcise() -> void:
	_play_sfx(_sfx_exorcise, -7.0)

func play_freeze() -> void:
	_play_sfx(_sfx_freeze, -9.0)

func play_thaw() -> void:
	_play_sfx(_sfx_thaw, -10.0)

func play_tab() -> void:
	_play_sfx(_sfx_tab, -15.0)

func play_alert() -> void:
	_play_sfx(_sfx_alert, -9.0)

func play_level_up() -> void:
	_play_sfx(_sfx_level_up, -6.0)

func play_purge_wave() -> void:
	_play_sfx(_sfx_purge_wave, -7.0)

func _play_sfx(stream: AudioStreamWAV, db: float) -> void:
	if muted or stream == null or _sfx_players.is_empty():
		return
	var p := _sfx_players[_sfx_cursor]
	_sfx_cursor = (_sfx_cursor + 1) % _sfx_players.size()
	p.stream = stream
	p.volume_db = db
	p.play()

func _make_wav(samples: PackedFloat32Array, loop: bool = false) -> AudioStreamWAV:
	var wav := AudioStreamWAV.new()
	wav.format = AudioStreamWAV.FORMAT_16_BITS
	wav.mix_rate = MIX_RATE
	wav.stereo = false
	if loop:
		wav.loop_mode = AudioStreamWAV.LOOP_FORWARD
		wav.loop_begin = 0
		wav.loop_end = samples.size()

	var bytes := PackedByteArray()
	bytes.resize(samples.size() * 2)
	for i in range(samples.size()):
		var v := int(clampf(samples[i], -1.0, 1.0) * 32767.0)
		bytes.encode_s16(i * 2, v)
	wav.data = bytes
	return wav

func _build_winter_ambient(seconds: float) -> AudioStreamWAV:
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)
	var lp: float = 0.0
	var rng := RandomNumberGenerator.new()
	rng.seed = 90210

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var env := 0.75 + 0.25 * sin(TAU * t / seconds)
		var white := rng.randf_range(-1.0, 1.0)
		lp = lp * 0.96 + white * 0.04
		var drone := sin(TAU * 73.42 * t) * 0.14 + sin(TAU * 110.0 * t) * 0.08
		buf[i] = (lp * 0.55 + drone) * env * 0.45
	return _make_wav(buf, true)

func _build_freeze_sfx() -> AudioStreamWAV:
	var seconds := 0.42
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)
	var rng := RandomNumberGenerator.new()
	rng.seed = 42

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var env := exp(-t * 7.5)
		var chime := sin(TAU * 1174.66 * t) * 0.35 + sin(TAU * 1760.0 * t) * 0.25 + sin(TAU * 2349.32 * t) * 0.18
		var frost_hiss := rng.randf_range(-1.0, 1.0) * exp(-t * 14.0) * 0.25
		buf[i] = (chime + frost_hiss) * env
	return _make_wav(buf)

func _build_thaw_sfx() -> AudioStreamWAV:
	var seconds := 0.36
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var env := exp(-t * 6.5) * minf(1.0, t * 28.0)
		var freq := lerpf(392.0, 587.33, t / seconds)
		buf[i] = (sin(TAU * freq * t) * 0.45 + sin(TAU * freq * 1.5 * t) * 0.2) * env
	return _make_wav(buf)

func _build_exorcise_sfx() -> AudioStreamWAV:
	var seconds := 0.55
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)
	var rng := RandomNumberGenerator.new()
	rng.seed = 777

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var crack := rng.randf_range(-1.0, 1.0) * exp(-t * 18.0) * 0.7
		var sub := sin(TAU * lerpf(135.0, 42.0, minf(1.0, t * 3.0)) * t) * exp(-t * 6.0) * 0.65
		var shard := sin(TAU * 1980.0 * t + sin(TAU * 310.0 * t) * 2.0) * exp(-t * 11.0) * 0.28
		buf[i] = clampf(crack + sub + shard, -1.0, 1.0)
	return _make_wav(buf)

func _build_tab_sfx() -> AudioStreamWAV:
	var seconds := 0.11
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var env := exp(-t * 28.0)
		buf[i] = (sin(TAU * 660.0 * t) * 0.3 + sin(TAU * 990.0 * t) * 0.18) * env
	return _make_wav(buf)

func _build_alert_sfx() -> AudioStreamWAV:
	var seconds := 0.48
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)

	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var pulse := 1.0 if fmod(t, 0.18) < 0.12 else 0.35
		var env := exp(-t * 4.5) * pulse
		buf[i] = (sin(TAU * 293.66 * t) * 0.4 + sin(TAU * 440.0 * t) * 0.25) * env
	return _make_wav(buf)

func _build_level_up_sfx() -> AudioStreamWAV:
	var seconds := 0.85
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)
	# D minor -> D major Slavic heroic arpeggio chord (D4, A4, D5, F#5, A5)
	var notes := [293.66, 440.0, 587.33, 739.99, 880.0]
	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var sum := 0.0
		for j in range(notes.size()):
			var onset := float(j) * 0.09
			if t >= onset:
				var dt := t - onset
				sum += sin(TAU * notes[j] * dt) * exp(-dt * 4.2) * 0.24
		buf[i] = clampf(sum, -1.0, 1.0)
	return _make_wav(buf)

func _build_purge_wave_sfx() -> AudioStreamWAV:
	var seconds := 0.65
	var n := int(seconds * MIX_RATE)
	var buf := PackedFloat32Array()
	buf.resize(n)
	var rng := RandomNumberGenerator.new()
	rng.seed = 1337
	for i in range(n):
		var t := float(i) / float(MIX_RATE)
		var sweep := lerpf(180.0, 1280.0, t / seconds)
		var env := sin(PI * (t / seconds)) * exp(-t * 2.2)
		var whoosh := rng.randf_range(-1.0, 1.0) * 0.22
		buf[i] = clampf((sin(TAU * sweep * t) * 0.45 + whoosh) * env, -1.0, 1.0)
	return _make_wav(buf)
