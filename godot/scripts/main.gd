extends Control

@onready var bridge: MarzannaBridge = $MarzannaBridge
@onready var sound: SoundForge = $SoundForge
@onready var vfx: RitualVfx = $RitualVfx
@onready var bg_shader_rect: ColorRect = %FrostBackdrop
@onready var main_margin: MarginContainer = $Margin

# Header
@onready var season_badge: Label = %SeasonBadge
@onready var rank_label: Label = %RankLabel
@onready var sparks_label: Label = %SparksLabel
@onready var cpu_meter: Label = %CpuMeter
@onready var ram_meter: Label = %RamMeter
@onready var net_meter: Label = %NetMeter
@onready var update_btn: Button = %UpdateButton
@onready var status_label: Label = %StatusLabel
@onready var mute_btn: Button = %MuteButton
@onready var tabs: TabContainer = %Tabs

# Hearth Defense & Raid Combat Bar
@onready var boss_bar: PanelContainer = %BossBar
@onready var shield_label: Label = %ShieldLabel
@onready var focus_label: Label = %FocusLabel
@onready var combo_label: Label = %ComboLabel
@onready var raid_title: Label = %RaidTitle
@onready var raid_hp_bar: ProgressBar = %RaidHpBar
@onready var boss_target_label: Label = %BossTargetLabel
@onready var skill_ward_btn: Button = %SkillWardBtn
@onready var skill_frost_btn: Button = %SkillFrostBtn
@onready var skill_perun_btn: Button = %SkillPerunBtn
@onready var skill_pyre_btn: Button = %SkillPyreBtn
@onready var skill_nova_btn: Button = %SkillNovaBtn

# Performance Tab (Tab 0)
@onready var portrait_shrine: PanelContainer = %PortraitShrine
@onready var sanctum_astrolabe: SanctumAstrolabe = %SanctumAstrolabe
@onready var altar_portrait: TextureRect = %AltarPortrait
@onready var shrine_title: Label = %ShrineTitle
@onready var shrine_subtitle: Label = %ShrineSubtitle
@onready var rank_progress: ProgressBar = %RankProgress
@onready var cpu_orb: ElementalOrb = %CpuOrb
@onready var mem_orb: ElementalOrb = %MemOrb
@onready var gpu_orb: ElementalOrb = %GpuOrb
@onready var disk_orb: ElementalOrb = %DiskOrb
@onready var net_orb: ElementalOrb = %NetOrb
@onready var win60_btn: Button = %Win60
@onready var win300_btn: Button = %Win300
@onready var win1800_btn: Button = %Win1800
@onready var altar_toggle_btn: Button = %AltarToggleBtn
@onready var perf_canvas: PerfCanvas = %PerfCanvas
@onready var core_heatmap: CoreHeatmap = %CoreHeatmap
@onready var altar_theater: PanelContainer = %AltarTheater
@onready var altar_video: VideoStreamPlayer = %AltarVideo
@onready var altar_overlay: Label = %AltarOverlay
@onready var perf_detail_label: RichTextLabel = %PerfDetailLabel
@onready var chronicle_label: RichTextLabel = %ChronicleLabel

# Processes Tab (Tab 1)
@onready var search_box: LineEdit = %SearchBox
@onready var tree_toggle: CheckButton = %TreeToggle
@onready var sort_option: OptionButton = %SortOption
@onready var priority_option: OptionButton = %PriorityOption
@onready var process_tree: Tree = %ProcessTree
@onready var inspector_tabs: TabContainer = %InspectorTabs
@onready var proc_inspector: RichTextLabel = %ProcInspector
@onready var modules_tree: Tree = %ModulesTree
@onready var handles_tree: Tree = %HandlesTree
@onready var proc_sockets_tree: Tree = %ProcSocketsTree

# Grimoire & Trials Tab (Tab 2)
@onready var hunt_text: RichTextLabel = %HuntText
@onready var trials_text: RichTextLabel = %TrialsText
@onready var bestiary_text: RichTextLabel = %BestiaryText
@onready var forge_header: Label = %ForgeHeader
@onready var talisman0_btn: Button = %Talisman0Btn
@onready var talisman1_btn: Button = %Talisman1Btn
@onready var talisman2_btn: Button = %Talisman2Btn
@onready var talisman3_btn: Button = %Talisman3Btn
@onready var talisman4_btn: Button = %Talisman4Btn
@onready var aura_frost_btn: Button = %AuraFrostBtn
@onready var aura_perun_btn: Button = %AuraPerunBtn
@onready var aura_svarog_btn: Button = %AuraSvarogBtn
@onready var aura_morana_btn: Button = %AuraMoranaBtn
@onready var grimoire_astrolabe: SanctumAstrolabe = %GrimoireAstrolabe
@onready var grimoire_portrait: TextureRect = %GrimoirePortrait

# System Info Tab (Tab 3)
@onready var sys_info_text: RichTextLabel = %SysInfoText

# Wardens & Gates Tab (Tab 4)
@onready var warden_tabs: TabContainer = %WardenTabs
@onready var svc_filter: LineEdit = %SvcFilter
@onready var services_tree: Tree = %ServicesTree
@onready var startup_tree: Tree = %StartupTree
@onready var sockets_tree: Tree = %SocketsTree
@onready var rule_pattern_edit: LineEdit = %RulePatternEdit
@onready var rule_cond_option: OptionButton = %RuleCondOption
@onready var rule_thresh_spin: SpinBox = %RuleThreshSpin
@onready var rule_action_option: OptionButton = %RuleActionOption
@onready var rules_tree: Tree = %RulesTree
@onready var ward_events_text: RichTextLabel = %WardEventsText

# Ascension Banner, Affinity Dialog & Update Dialog
@onready var ascension_banner: PanelContainer = %AscensionBanner
@onready var banner_title: Label = %BannerTitle
@onready var banner_sub: Label = %BannerSub
@onready var affinity_dialog: ConfirmationDialog = %AffinityDialog
@onready var affinity_info: Label = %AffinityInfo
@onready var core_grid: GridContainer = %CoreGrid
@onready var update_dialog: ConfirmationDialog = %UpdateDialog
@onready var update_status_label: Label = %UpdateStatusLabel
@onready var update_notes_text: RichTextLabel = %UpdateNotesText

var _game := MarzannaGameLoop.new()
var _poll_timer: float = 0.0
var _services_timer: float = 0.0
var _last_snapshot: Dictionary = {}
var _last_history: Array = []
var _last_services_net: Dictionary = {}
var _last_rules: Array = []
var _seen_rule_ts: int = 0

var _perf_mode: int = PerfCanvas.MetricMode.CPU
var _history_window: int = 60
var _selected_pid: int = -1
var _selected_proc: Dictionary = {}
var _boss_proc: Dictionary = {}
var _selected_service: String = ""
var _shake_strength: float = 0.0
var _bless_flash: float = 0.0
var _banner_timer: float = 0.0
var _prev_season: String = ""
var _icon_textures: Dictionary = {}
var _affinity_boxes: Array[CheckBox] = []
var _affinity_target_pid: int = -1
var _last_update_info: Dictionary = {}
var _app_version: String = "0.1.0"

func _ready() -> void:
	_app_version = bridge.get_app_version()
	if _app_version.is_empty():
		_app_version = "0.1.0"
	get_tree().get_root().title = "Marzanna v%s — Winter's Watch" % _app_version
	update_btn.text = "v%s • Oracle" % _app_version
	OS.low_processor_usage_mode = false

	_apply_obsidian_theme()
	_setup_controls()
	_load_flow_media()
	_apply_aura_visuals()
	_update_window_buttons()

	if bridge.summon_daemon_if_needed():
		status_label.text = "Connected"
		_refresh_all()
	else:
		status_label.text = "Daemon offline — start marzanna-daemon"

func _process(delta: float) -> void:
	_game.tick_realtime(delta)
	_render_combat_bar()

	if _shake_strength > 0.1:
		main_margin.position = Vector2(
			randf_range(-_shake_strength, _shake_strength),
			randf_range(-_shake_strength, _shake_strength)
		)
		_shake_strength = lerpf(_shake_strength, 0.0, delta * 12.0)
	else:
		main_margin.position = Vector2.ZERO

	if _bless_flash > 0.01:
		_bless_flash = lerpf(_bless_flash, 0.0, delta * 3.5)
		if altar_portrait.material is ShaderMaterial:
			(altar_portrait.material as ShaderMaterial).set_shader_parameter("bless_flash", _bless_flash)
		if grimoire_portrait.material is ShaderMaterial:
			(grimoire_portrait.material as ShaderMaterial).set_shader_parameter("bless_flash", _bless_flash)

	if _banner_timer > 0.0:
		_banner_timer -= delta
		if _banner_timer <= 0.0:
			var tw := create_tween()
			tw.tween_property(ascension_banner, "modulate:a", 0.0, 0.35)
			tw.tween_callback(func() -> void: ascension_banner.visible = false)

	_poll_timer += delta
	if _poll_timer >= 1.0:
		_poll_timer = 0.0
		_refresh_telemetry()

	_services_timer += delta
	if _services_timer >= 4.0 and tabs.current_tab == 4:
		_services_timer = 0.0
		_refresh_wardens()

func _apply_obsidian_theme() -> void:
	var th := Theme.new()
	th.default_font_size = 13

	var panel_sb := StyleBoxFlat.new()
	panel_sb.bg_color = Color(0.042, 0.064, 0.102, 0.90)
	panel_sb.border_color = Color(0.22, 0.62, 0.82, 0.45)
	panel_sb.set_border_width_all(1)
	panel_sb.set_corner_radius_all(6)
	panel_sb.set_content_margin_all(8)
	th.set_stylebox("panel", "PanelContainer", panel_sb)
	th.set_stylebox("panel", "TabContainer", panel_sb)

	var btn_normal := StyleBoxFlat.new()
	btn_normal.bg_color = Color(0.075, 0.118, 0.184, 0.95)
	btn_normal.border_color = Color(0.25, 0.65, 0.85, 0.48)
	btn_normal.set_border_width_all(1)
	btn_normal.set_corner_radius_all(5)
	btn_normal.set_content_margin_all(6)

	var btn_hover := btn_normal.duplicate()
	btn_hover.bg_color = Color(0.11, 0.19, 0.30, 0.98)
	btn_hover.border_color = Color(0.42, 0.86, 0.98, 0.88)

	var btn_pressed := btn_normal.duplicate()
	btn_pressed.bg_color = Color(0.16, 0.34, 0.48, 1.0)
	btn_pressed.border_color = Color(0.55, 0.94, 1.0, 1.0)

	th.set_stylebox("normal", "Button", btn_normal)
	th.set_stylebox("hover", "Button", btn_hover)
	th.set_stylebox("pressed", "Button", btn_pressed)
	th.set_stylebox("normal", "OptionButton", btn_normal)
	th.set_stylebox("hover", "OptionButton", btn_hover)

	var tab_sel := StyleBoxFlat.new()
	tab_sel.bg_color = Color(0.09, 0.18, 0.28, 0.98)
	tab_sel.border_color = Color(0.38, 0.86, 0.98, 0.95)
	tab_sel.border_width_top = 2
	tab_sel.border_width_left = 1
	tab_sel.border_width_right = 1
	tab_sel.set_corner_radius_all(4)
	tab_sel.set_content_margin_all(8)

	var tab_unsel := StyleBoxFlat.new()
	tab_unsel.bg_color = Color(0.045, 0.068, 0.11, 0.85)
	tab_unsel.border_color = Color(0.18, 0.35, 0.48, 0.35)
	tab_unsel.set_border_width_all(1)
	tab_unsel.set_corner_radius_all(4)
	tab_unsel.set_content_margin_all(8)

	th.set_stylebox("tab_selected", "TabContainer", tab_sel)
	th.set_stylebox("tab_unselected", "TabContainer", tab_unsel)
	th.set_stylebox("tab_hovered", "TabContainer", btn_hover)

	var tree_bg := StyleBoxFlat.new()
	tree_bg.bg_color = Color(0.032, 0.048, 0.078, 0.92)
	tree_bg.border_color = Color(0.20, 0.54, 0.74, 0.42)
	tree_bg.set_border_width_all(1)
	tree_bg.set_corner_radius_all(5)
	th.set_stylebox("panel", "Tree", tree_bg)

	var line_sb := tree_bg.duplicate()
	line_sb.set_content_margin_all(6)
	th.set_stylebox("normal", "LineEdit", line_sb)

	var pb_bg := StyleBoxFlat.new()
	pb_bg.bg_color = Color(0.04, 0.07, 0.12, 1.0)
	pb_bg.set_corner_radius_all(4)
	var pb_fill := StyleBoxFlat.new()
	pb_fill.bg_color = Color(0.34, 0.84, 0.98, 1.0)
	pb_fill.set_corner_radius_all(4)
	th.set_stylebox("background", "ProgressBar", pb_bg)
	th.set_stylebox("fill", "ProgressBar", pb_fill)

	theme = th

func _setup_controls() -> void:
	tabs.set_tab_title(0, "Puls Żywiołów • Performance")
	tabs.set_tab_title(1, "Księga Dusz • Processes")
	tabs.set_tab_title(2, "Sanktuarium • Forge & Codex")
	tabs.set_tab_title(3, "Kronika Sprzętu • System")
	tabs.set_tab_title(4, "Strażnicy • Wardens & Gates")

	inspector_tabs.set_tab_title(0, "Overview & CmdLine")
	inspector_tabs.set_tab_title(1, "Modules / DLLs")
	inspector_tabs.set_tab_title(2, "Open Handles")
	inspector_tabs.set_tab_title(3, "Threads & Sockets")

	warden_tabs.set_tab_title(0, "Services")
	warden_tabs.set_tab_title(1, "Startup Apps")
	warden_tabs.set_tab_title(2, "Open Sockets")
	warden_tabs.set_tab_title(3, "Automation Wards")

	sort_option.clear()
	sort_option.add_item("Sort: CPU %", 0)
	sort_option.add_item("Sort: Memory", 1)
	sort_option.add_item("Sort: Name", 2)
	sort_option.add_item("Sort: PID", 3)
	sort_option.add_item("Sort: Handles", 4)
	sort_option.add_item("Sort: I/O Rate", 5)

	priority_option.clear()
	priority_option.add_item("Idle", 0)
	priority_option.add_item("Below Normal", 1)
	priority_option.add_item("Normal", 2)
	priority_option.add_item("Above Normal", 3)
	priority_option.add_item("High", 4)
	priority_option.add_item("Realtime", 5)
	priority_option.select(2)

	rule_cond_option.clear()
	rule_cond_option.add_item("CPU % >=", 0)
	rule_cond_option.add_item("RAM MiB >=", 1)

	rule_action_option.clear()
	rule_action_option.add_item("Alert", 0)
	rule_action_option.add_item("Freeze", 1)
	rule_action_option.add_item("Exorcise", 2)

	process_tree.columns = 8
	process_tree.set_column_title(0, "Spirit (Process)")
	process_tree.set_column_title(1, "PID")
	process_tree.set_column_title(2, "CPU %")
	process_tree.set_column_title(3, "Memory")
	process_tree.set_column_title(4, "I/O Rate")
	process_tree.set_column_title(5, "Thr / Hnd")
	process_tree.set_column_title(6, "State")
	process_tree.set_column_title(7, "Mythic Class")
	process_tree.column_titles_visible = true
	process_tree.set_column_expand(0, true)
	process_tree.set_column_custom_minimum_width(1, 68)
	process_tree.set_column_custom_minimum_width(2, 76)
	process_tree.set_column_custom_minimum_width(3, 98)
	process_tree.set_column_custom_minimum_width(4, 118)
	process_tree.set_column_custom_minimum_width(5, 90)
	process_tree.set_column_custom_minimum_width(6, 78)
	process_tree.set_column_custom_minimum_width(7, 132)

	modules_tree.columns = 4
	modules_tree.set_column_title(0, "Module")
	modules_tree.set_column_title(1, "Size")
	modules_tree.set_column_title(2, "Base Address")
	modules_tree.set_column_title(3, "Path")
	modules_tree.column_titles_visible = true
	modules_tree.set_column_expand(3, true)

	handles_tree.columns = 3
	handles_tree.set_column_title(0, "Kernel Object Type")
	handles_tree.set_column_title(1, "Type Index")
	handles_tree.set_column_title(2, "Open Handles")
	handles_tree.column_titles_visible = true
	handles_tree.set_column_expand(0, true)

	proc_sockets_tree.columns = 4
	proc_sockets_tree.set_column_title(0, "Kind / Proto")
	proc_sockets_tree.set_column_title(1, "Local / Thread ID")
	proc_sockets_tree.set_column_title(2, "Remote / Base Pri")
	proc_sockets_tree.set_column_title(3, "State")
	proc_sockets_tree.column_titles_visible = true
	proc_sockets_tree.set_column_expand(1, true)
	proc_sockets_tree.set_column_expand(2, true)

	services_tree.columns = 6
	services_tree.set_column_title(0, "Display Name")
	services_tree.set_column_title(1, "Service ID")
	services_tree.set_column_title(2, "State")
	services_tree.set_column_title(3, "Startup")
	services_tree.set_column_title(4, "PID")
	services_tree.set_column_title(5, "Account")
	services_tree.column_titles_visible = true
	services_tree.set_column_expand(0, true)

	startup_tree.columns = 4
	startup_tree.set_column_title(0, "Entry")
	startup_tree.set_column_title(1, "Scope")
	startup_tree.set_column_title(2, "Location")
	startup_tree.set_column_title(3, "Command")
	startup_tree.column_titles_visible = true
	startup_tree.set_column_expand(3, true)

	sockets_tree.columns = 6
	sockets_tree.set_column_title(0, "Proto")
	sockets_tree.set_column_title(1, "Local")
	sockets_tree.set_column_title(2, "Remote")
	sockets_tree.set_column_title(3, "State")
	sockets_tree.set_column_title(4, "PID")
	sockets_tree.set_column_title(5, "Process")
	sockets_tree.column_titles_visible = true
	sockets_tree.set_column_expand(1, true)
	sockets_tree.set_column_expand(2, true)

	rules_tree.columns = 4
	rules_tree.set_column_title(0, "Ward Name")
	rules_tree.set_column_title(1, "Pattern")
	rules_tree.set_column_title(2, "Threshold")
	rules_tree.set_column_title(3, "Rite")
	rules_tree.column_titles_visible = true
	rules_tree.set_column_expand(0, true)

func _load_flow_media() -> void:
	var portrait_path := "res://assets/images/marzanna_portrait.png"
	if ResourceLoader.exists(portrait_path):
		var tex := load(portrait_path)
		if tex:
			altar_portrait.texture = tex
			grimoire_portrait.texture = tex

	var video_path := "res://assets/media/marzanna_altar_loop.ogv"
	var stream: VideoStream = null
	if ResourceLoader.exists(video_path):
		stream = load(video_path) as VideoStream
	if stream == null and FileAccess.file_exists(video_path):
		var theora := VideoStreamTheora.new()
		theora.file = video_path
		stream = theora

	if stream != null:
		altar_video.stream = stream
		altar_video.loop = true
		altar_video.play()
		altar_overlay.text = "ALTAR OF WINTER • FLOW SANCTUM"
	else:
		altar_overlay.text = "Altar video missing"

func _apply_aura_visuals() -> void:
	var pal := _game.get_aura_palette()
	var primary: Color = pal["primary"]
	var aurora: Color = pal["aurora"]
	var ember: Color = pal["ember"]

	if bg_shader_rect.material is ShaderMaterial:
		var mat := bg_shader_rect.material as ShaderMaterial
		mat.set_shader_parameter("frost_color", primary)
		mat.set_shader_parameter("aurora_color", aurora)
		mat.set_shader_parameter("ember_color", ember)

	if altar_portrait.material is ShaderMaterial:
		(altar_portrait.material as ShaderMaterial).set_shader_parameter("aura_color", primary)
	if grimoire_portrait.material is ShaderMaterial:
		(grimoire_portrait.material as ShaderMaterial).set_shader_parameter("aura_color", primary)

	perf_canvas.primary_color = Color(primary.r * 1.15, primary.g * 1.15, primary.b * 1.15, 1.0)
	perf_canvas.secondary_color = Color(ember.r * 1.15, ember.g * 1.15, ember.b * 1.15, 1.0)
	vfx.set_environment(_game.blizzard_intensity, primary)
	_render_grimoire_tab()

func _refresh_all() -> void:
	_refresh_telemetry()
	_refresh_wardens()

func _refresh_telemetry() -> void:
	if not bridge.is_daemon_connected() and not bridge.connect_daemon():
		status_label.text = "Daemon offline"
		return

	var snap_raw := bridge.fetch_snapshot_json()
	if snap_raw.is_empty():
		return
	var snap_parsed = JSON.parse_string(snap_raw)
	if typeof(snap_parsed) != TYPE_DICTIONARY or snap_parsed.get("type", "") != "Snapshot":
		return
	_last_snapshot = snap_parsed.get("payload", {})

	var hist_raw := bridge.fetch_history_json(_history_window)
	if not hist_raw.is_empty():
		var hist_parsed = JSON.parse_string(hist_raw)
		if typeof(hist_parsed) == TYPE_DICTIONARY and hist_parsed.get("type", "") == "History":
			_last_history = hist_parsed.get("payload", [])

	var perf: Dictionary = _last_snapshot.get("perf", {})
	var cpu := float(perf.get("cpu_total_percent", 0.0))
	var mem_u := float(perf.get("mem_used_bytes", 0))
	var mem_t := maxf(float(perf.get("mem_total_bytes", 1)), 1.0)
	_game.update_telemetry(cpu, mem_u / mem_t, 1.0)

	if _prev_season != "" and _prev_season != _game.season_name and _game.season_name == "Gniew Marzanny":
		sound.play_alert()
	_prev_season = _game.season_name

	var events: Array = _last_snapshot.get("recent_rule_events", [])
	for ev in events:
		var ts := int(ev.get("timestamp_ms", 0))
		if ts > _seen_rule_ts:
			_seen_rule_ts = ts
			_game.record_ward_event("Ward [%s]: %s" % [str(ev.get("rule_name", "")), str(ev.get("detail", ""))])
			sound.play_alert()

	_flush_announcements()

	var pal := _game.get_aura_palette()
	var primary: Color = pal["primary"]
	var cpu_mhz := int(perf.get("cpu_freq_mhz", 0))

	vfx.set_environment(_game.blizzard_intensity, primary)
	sound.set_blizzard_intensity(_game.blizzard_intensity)
	sanctum_astrolabe.set_state(primary, _game.blizzard_intensity, cpu_mhz)
	grimoire_astrolabe.set_state(primary, _game.blizzard_intensity, cpu_mhz)

	if bg_shader_rect.material is ShaderMaterial:
		var mat := bg_shader_rect.material as ShaderMaterial
		mat.set_shader_parameter("heat_ratio", _game.blizzard_intensity)
		mat.set_shader_parameter("frost_intensity", lerpf(0.26, 0.72, _game.blizzard_intensity))

	if altar_portrait.material is ShaderMaterial:
		(altar_portrait.material as ShaderMaterial).set_shader_parameter("heat_ratio", _game.blizzard_intensity)
	if grimoire_portrait.material is ShaderMaterial:
		(grimoire_portrait.material as ShaderMaterial).set_shader_parameter("heat_ratio", _game.blizzard_intensity)

	if portrait_shrine.material is ShaderMaterial:
		var pmat := portrait_shrine.material as ShaderMaterial
		pmat.set_shader_parameter("rim_color", _game.season_color)
		pmat.set_shader_parameter("active_glow", lerpf(0.25, 0.95, _game.blizzard_intensity))

	_update_boss_target()
	_render_header()
	_render_combat_bar()
	_render_performance_tab()
	if tabs.current_tab == 1:
		_render_processes()
	elif tabs.current_tab == 2:
		_render_grimoire_tab()
	elif tabs.current_tab == 3:
		_render_system_info()
	_render_ward_events()

func _update_boss_target() -> void:
	var procs: Array = _last_snapshot.get("processes", [])
	var my_pid := OS.get_process_id()
	_boss_proc = {}
	for p in procs:
		var pid := int(p.get("pid", 0))
		if pid > 4 and pid != my_pid and str(p.get("status", "")) != "Frozen":
			_boss_proc = p
			break

func _render_combat_bar() -> void:
	shield_label.text = "SHD %.0f/%.0f" % [_game.hearth_shield, _game.get_max_shield()]
	focus_label.text = "FOC %.0f/100" % _game.frost_focus
	if _game.combo_count > 0:
		combo_label.text = "COMBO x%.2f (%.0fs)" % [_game.get_combo_multiplier(), _game.combo_timer]
	else:
		combo_label.text = "COMBO x%.2f" % _game.get_combo_multiplier()

	raid_title.text = "WAVE %d: %s" % [_game.raid_wave, _game.get_raid_boss_name().to_upper()]
	raid_hp_bar.max_value = _game.boss_max_hp
	raid_hp_bar.value = _game.boss_hp

	var tgt := _selected_proc if _selected_pid > 0 else _boss_proc
	if tgt.is_empty():
		boss_target_label.text = "Target: Realm Calm"
	else:
		boss_target_label.text = "Target: %s (%d • %.1f%%)" % [str(tgt.get("name", "")), int(tgt.get("pid", 0)), float(tgt.get("cpu_percent", 0.0))]

	_fmt_skill_btn(skill_ward_btn, "ward_strike", "[1] Ward Strike (12F)")
	_fmt_skill_btn(skill_frost_btn, "frost_lance", "[2] Frost Lance • Freeze (15F)")
	_fmt_skill_btn(skill_perun_btn, "perun_bolt", "[3] Perun Bolt • Throttle (10F)")
	_fmt_skill_btn(skill_pyre_btn, "cleansing_pyre", "[4] Pyre • Exorcise (25F)")
	if _game.solstice_charge >= 100.0 and not _game.cooldowns.has("solstice_nova"):
		skill_nova_btn.text = "[5] SOLSTICE NOVA READY! (ULT)"
	else:
		_fmt_skill_btn(skill_nova_btn, "solstice_nova", "[5] Solstice Nova (50F | %.0f%%)" % _game.solstice_charge)

func _fmt_skill_btn(btn: Button, id: String, base_label: String) -> void:
	if _game.cooldowns.has(id):
		btn.text = "%s [%.1fs]" % [base_label, float(_game.cooldowns[id])]
	else:
		btn.text = base_label

func _flush_announcements() -> void:
	if _game.pending_announcements.is_empty():
		return
	var ann: Dictionary = _game.pending_announcements.pop_front()
	banner_title.text = str(ann.get("title", "MILESTONE"))
	banner_sub.text = str(ann.get("subtitle", ""))
	ascension_banner.visible = true
	ascension_banner.modulate = Color(1, 1, 1, 0)
	ascension_banner.position.y = -40.0
	var tw := create_tween().set_parallel(true)
	tw.tween_property(ascension_banner, "modulate:a", 1.0, 0.3)
	tw.tween_property(ascension_banner, "position:y", 18.0, 0.35).set_trans(Tween.TRANS_BACK).set_ease(Tween.EASE_OUT)
	_banner_timer = 4.2
	sound.play_level_up()
	if str(ann.get("kind", "")) == "rank":
		vfx.spawn_level_up(get_viewport_rect().size * Vector2(0.5, 0.25), banner_title.text)

func _render_header() -> void:
	var perf: Dictionary = _last_snapshot.get("perf", {})
	var cpu := float(perf.get("cpu_total_percent", 0.0))
	var mem_u := float(perf.get("mem_used_bytes", 0)) / 1073741824.0
	var mem_t := maxf(float(perf.get("mem_total_bytes", 1)) / 1073741824.0, 0.01)
	var rx_k := float(perf.get("net_rx_bytes_per_sec", 0)) / 1024.0
	var tx_k := float(perf.get("net_tx_bytes_per_sec", 0)) / 1024.0

	season_badge.text = "%s (%s)" % [_game.season_name, _game.season_subtitle]
	season_badge.add_theme_color_override("font_color", _game.season_color)

	var rp := _game.get_rank_progress()
	rank_label.text = str(rp.get("title", "Stróż Iskry"))
	shrine_title.text = str(rp.get("title", "Stróż Iskry"))
	shrine_subtitle.text = "Next: %s" % str(rp.get("next", "Apex"))
	rank_progress.value = clampf(float(rp.get("progress", 0.0)) * 100.0, 0.0, 100.0)

	sparks_label.text = "Iskry: %d  |  Sława: %d" % [_game.sparks, _game.renown]
	cpu_meter.text = "CPU %.1f%%" % cpu
	ram_meter.text = "RAM %.1f/%.1fG" % [mem_u, mem_t]
	net_meter.text = "NET ↓%.0f ↑%.0fK" % [rx_k, tx_k]
	status_label.text = "Live • %s" % str(_last_snapshot.get("system_info", {}).get("hostname", "Host"))

func _render_performance_tab() -> void:
	var perf: Dictionary = _last_snapshot.get("perf", {})
	var cpu := float(perf.get("cpu_total_percent", 0.0))
	var cpu_mhz := int(perf.get("cpu_freq_mhz", 0))
	var mem_u := float(perf.get("mem_used_bytes", 0)) / 1073741824.0
	var mem_t := maxf(float(perf.get("mem_total_bytes", 1)) / 1073741824.0, 0.01)
	var gpus: Array = perf.get("gpus", [])
	var gpu_pct := 0.0
	var gpu_txt := "N/A"
	if gpus.size() > 0:
		var u = gpus[0].get("utilization_percent", null)
		var vu = gpus[0].get("memory_used_bytes", null)
		if u != null:
			gpu_pct = float(u)
		if u != null and vu != null:
			gpu_txt = "%.0f%% • %.1fG VRAM" % [gpu_pct, float(vu) / 1073741824.0]
		elif u != null:
			gpu_txt = "%.0f%%" % gpu_pct
		else:
			gpu_txt = "Active"
	var disk_rd := float(perf.get("disk_read_bytes_per_sec", 0)) / 1048576.0
	var disk_wr := float(perf.get("disk_write_bytes_per_sec", 0)) / 1048576.0
	var disk_act := float(perf.get("disk_active_percent", 0.0))
	var net_rx := float(perf.get("net_rx_bytes_per_sec", 0)) / 1024.0
	var net_tx := float(perf.get("net_tx_bytes_per_sec", 0)) / 1024.0

	var pal := _game.get_aura_palette()
	var primary: Color = pal["primary"]
	var ember: Color = pal["ember"]

	cpu_orb.set_reading(cpu / 100.0, "%.1f%% • %.2f GHz" % [cpu, float(cpu_mhz) / 1000.0], _perf_mode == 0, primary)
	mem_orb.set_reading(mem_u / mem_t, "%.1f / %.1f GiB" % [mem_u, mem_t], _perf_mode == 1, Color(0.55, 0.72, 1.0))
	gpu_orb.set_reading(gpu_pct / 100.0, gpu_txt, _perf_mode == 2, Color(0.45, 0.96, 0.78))
	disk_orb.set_reading(maxf(disk_act / 100.0, clampf((disk_rd + disk_wr) / 250.0, 0.0, 1.0)), "R %.1f / W %.1f M/s" % [disk_rd, disk_wr], _perf_mode == 3, ember)
	net_orb.set_reading(clampf((net_rx + net_tx) / 8192.0, 0.0, 1.0), "↓ %.0f / ↑ %.0f K/s" % [net_rx, net_tx], _perf_mode == 4, Color(0.75, 0.65, 1.0))

	var win_label := "Last %ds" % _history_window if _history_window < 120 else "Last %dm" % (_history_window / 60)
	var titles := {
		PerfCanvas.MetricMode.CPU: "Biegun Zimna — CPU Utilization (%)",
		PerfCanvas.MetricMode.MEMORY: "Studnia Pamięci — RAM (Primary) & Commit (Secondary)",
		PerfCanvas.MetricMode.GPU: "Oko Peruna — GPU Engine (Primary) & VRAM (Secondary)",
		PerfCanvas.MetricMode.DISK: "Żarna Dysków — Read (Primary) / Write (Secondary) MiB/s",
		PerfCanvas.MetricMode.NETWORK: "Wiatry Sieci — RX (Primary) / TX (Secondary) KiB/s",
	}
	perf_canvas.set_data(_perf_mode, _last_history, titles.get(_perf_mode, "Telemetry"), win_label)

	var cores: Array = perf.get("cpu_per_core", [])
	var core_mhz: Array = perf.get("cpu_per_core_mhz", [])
	core_heatmap.visible = (_perf_mode == PerfCanvas.MetricMode.CPU)
	if core_heatmap.visible:
		core_heatmap.set_cores(cores, core_mhz)

	var detail_lines := PackedStringArray()
	match _perf_mode:
		PerfCanvas.MetricMode.CPU:
			var info: Dictionary = _last_snapshot.get("system_info", {})
			var temp_str := (" | Temp %.1f°C" % float(info["thermal_c"])) if info.get("thermal_c", null) != null else ""
			detail_lines.append("[b]%s[/b]" % str(info.get("cpu_brand", "CPU")))
			detail_lines.append("Cores: %dP / %dL  |  Speed: %.2f GHz (Base %.2f)%s" % [int(info.get("physical_cores", 0)), int(info.get("logical_cores", 0)), float(cpu_mhz) / 1000.0, float(info.get("cpu_base_mhz", 0)) / 1000.0, temp_str])
			detail_lines.append("Procs: %d  |  Threads: %d  |  Handles: %d  |  Uptime: %s" % [int(perf.get("total_processes", 0)), int(perf.get("total_threads", 0)), int(perf.get("total_handles", 0)), _format_uptime(int(info.get("uptime_secs", 0)))])
		PerfCanvas.MetricMode.MEMORY:
			var cu := float(perf.get("commit_used_bytes", 0)) / 1073741824.0
			var cl := float(perf.get("commit_limit_bytes", 0)) / 1073741824.0
			var kp := float(perf.get("kernel_paged_bytes", 0)) / 1048576.0
			var knp := float(perf.get("kernel_nonpaged_bytes", 0)) / 1048576.0
			detail_lines.append("[b]Physical RAM:[/b] %.2f / %.2f GiB (%.0f%%)" % [mem_u, mem_t, (mem_u / mem_t) * 100.0])
			detail_lines.append("[b]Committed:[/b] %.2f / %.2f GiB  |  [b]Kernel Pool:[/b] %.0f MiB Paged / %.0f MiB Non-Paged" % [cu, cl, kp, knp])
		PerfCanvas.MetricMode.GPU:
			for g in gpus:
				var vu = g.get("memory_used_bytes", null)
				var vt = g.get("memory_total_bytes", null)
				var vram_str := "%.2f / %.2f GiB" % [float(vu) / 1073741824.0, float(vt) / 1073741824.0] if (vu != null and vt != null) else "?"
				detail_lines.append("[b]%s[/b] (%s) • %s" % [str(g.get("name", "")), str(g.get("vendor", "")), str(g.get("pci", ""))])
				detail_lines.append("VRAM: %s  |  3D: %.0f%%  |  Copy: %.0f%%  |  Video: %.0f%%" % [vram_str, float(g.get("engine_3d_percent", 0.0)), float(g.get("engine_copy_percent", 0.0)), float(g.get("engine_video_percent", 0.0))])
		PerfCanvas.MetricMode.DISK:
			detail_lines.append("[b]Physical Disk Active:[/b] %.1f%%  |  Read %.2f MiB/s  |  Write %.2f MiB/s" % [disk_act, disk_rd, disk_wr])
			for d in _last_snapshot.get("disks", []):
				detail_lines.append("• [b]%s[/b] (%s, %s) — %.1f / %.1f GiB free" % [str(d.get("mount_point", "")), str(d.get("file_system", "")), str(d.get("drive_type", "")), float(d.get("available_bytes", 0)) / 1073741824.0, float(d.get("total_bytes", 0)) / 1073741824.0])
		PerfCanvas.MetricMode.NETWORK:
			for n in _last_snapshot.get("networks", []):
				detail_lines.append("[b]%s[/b] (%s, %d Mbps) — ↓%.1f KiB/s  ↑%.1f KiB/s" % [str(n.get("name", "")), str(n.get("ipv4", "")), int(n.get("link_speed_mbps", 0)), float(n.get("rx_bytes_per_sec", 0)) / 1024.0, float(n.get("tx_bytes_per_sec", 0)) / 1024.0])

	perf_detail_label.text = "\n".join(detail_lines)

	var chron := PackedStringArray([
		"[b]Hearth Chronicle[/b] • Wave %d • Best Combo x%d • Exorcisms %d • Frozen %d" % [_game.raid_wave, _game.best_combo, _game.exorcisms, _game.freezes],
	])
	for line in _game.chronicle:
		chron.append("• " + line)
	chronicle_label.text = "\n".join(chron)

func _render_grimoire_tab() -> void:
	var hunt := _game.get_active_hunt_info()
	hunt_text.text = "[b]ŁOWY ZIMY — ACTIVE WINTER HUNT[/b]  (Completed: %d)\n[color=#ffd866]%s[/color] [%d/%d] — %s" % [
		_game.hunts_completed,
		str(hunt["title"]),
		int(hunt["cur"]),
		int(hunt["goal"]),
		str(hunt["desc"]),
	]

	var t_lines := PackedStringArray(["[b]PRÓBY ZIMY — HEARTHKEEPER TRIALS[/b]"])
	for tr in _game.get_trials_status():
		var mark := "[color=#70f0c0][DONE][/color]" if bool(tr["done"]) else "[color=#66dcff][%d/%d][/color]" % [int(tr["cur"]), int(tr["goal"])]
		t_lines.append("%s [b]%s[/b] — %s" % [mark, str(tr["title"]), str(tr["desc"])])
	trials_text.text = "\n".join(t_lines)

	var b_lines := PackedStringArray([
		"[b]BESTIARIUSZ — SPIRIT CODEX[/b]",
		"• Strzyga: %d  |  Bies: %d  |  Duch: %d  |  Iskierka: %d" % [int(_game.bestiary.get("strzyga", 0)), int(_game.bestiary.get("bies", 0)), int(_game.bestiary.get("duch", 0)), int(_game.bestiary.get("iskierka", 0))],
		"• Raid Bosses Vanquished: %d  |  Top Foe: %s (%.1f%%)" % [_game.bosses_defeated, str(_game.bestiary.get("top_foe", "None")), float(_game.bestiary.get("top_foe_cpu", 0.0))],
		"",
		"[b]RELIKWIE — SACRED RELICS (%d/%d)[/b]" % [_game.unlocked_relics.size(), MarzannaGameLoop.RELIC_DEFS.size()],
	])
	for r in MarzannaGameLoop.RELIC_DEFS:
		var has_r := str(r["id"]) in _game.unlocked_relics
		var badge := "[color=#ffd866]★[/color]" if has_r else "[color=#6b7d94]○[/color]"
		b_lines.append("%s [b]%s[/b] — %s" % [badge, str(r["name"]), str(r["desc"])])
	bestiary_text.text = "\n".join(b_lines)

	forge_header.text = "KUŹNIA RUN — RUNE FORGE (%d/3 TALISMANS EQUIPPED)" % _game.equipped_talismans.size()
	var t_btns := [talisman0_btn, talisman1_btn, talisman2_btn, talisman3_btn, talisman4_btn]
	for i in range(MarzannaGameLoop.TALISMAN_DEFS.size()):
		var def: Dictionary = MarzannaGameLoop.TALISMAN_DEFS[i]
		var tid := str(def["id"])
		var btn: Button = t_btns[i]
		if tid in _game.equipped_talismans:
			btn.text = "★ %s [EQUIPPED] — %s" % [str(def["name"]), str(def["desc"])]
		elif tid in _game.crafted_talismans:
			btn.text = "%s [EQUIP] — %s" % [str(def["name"]), str(def["desc"])]
		else:
			btn.text = "Forge %s (%d Iskry) — %s" % [str(def["name"]), int(def["cost"]), str(def["desc"])]

	_update_aura_btn(aura_frost_btn, "frost")
	_update_aura_btn(aura_perun_btn, "perun")
	_update_aura_btn(aura_svarog_btn, "svarog")
	_update_aura_btn(aura_morana_btn, "morana")

func _update_aura_btn(btn: Button, aura_id: String) -> void:
	var cfg: Dictionary = MarzannaGameLoop.AURAS[aura_id]
	var label := str(cfg["name"])
	if _game.active_aura == aura_id:
		btn.text = "★ " + label + " (Active)"
	elif aura_id in _game.unlocked_auras:
		btn.text = label + " (Equip)"
	else:
		btn.text = "%s (%d Iskry)" % [label, int(cfg["cost"])]

func _render_processes() -> void:
	var query := search_box.text.strip_edges().to_lower()
	var procs: Array = _last_snapshot.get("processes", []).duplicate()
	var sort_idx := sort_option.selected
	procs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		match sort_idx:
			1: return float(a.get("memory_bytes", 0)) > float(b.get("memory_bytes", 0))
			2: return str(a.get("name", "")).to_lower() < str(b.get("name", "")).to_lower()
			3: return int(a.get("pid", 0)) < int(b.get("pid", 0))
			4: return int(a.get("handle_count", 0)) > int(b.get("handle_count", 0))
			5: return (int(a.get("io_read_bytes_per_sec", 0)) + int(a.get("io_write_bytes_per_sec", 0))) > (int(b.get("io_read_bytes_per_sec", 0)) + int(b.get("io_write_bytes_per_sec", 0)))
			_: return float(a.get("cpu_percent", 0.0)) > float(b.get("cpu_percent", 0.0))
	)

	var missing_paths := PackedStringArray()
	var check_count := 0
	for proc in procs:
		var ep := str(proc.get("exe_path", ""))
		if not ep.is_empty() and not _icon_textures.has(ep):
			missing_paths.append(ep)
		check_count += 1
		if check_count >= 120:
			break
	if missing_paths.size() > 0:
		var new_icons: Dictionary = bridge.fetch_process_icons(missing_paths)
		for k in new_icons.keys():
			_icon_textures[k] = new_icons[k]

	process_tree.clear()
	var root := process_tree.create_item()
	var shown := 0

	if tree_toggle.button_pressed and query.is_empty():
		var nodes_by_pid: Dictionary = {}
		for proc in procs:
			if shown >= 280:
				break
			var pid := int(proc.get("pid", 0))
			var ppid = proc.get("parent_pid", null)
			var parent_item: TreeItem = root
			if ppid != null and nodes_by_pid.has(int(ppid)):
				parent_item = nodes_by_pid[int(ppid)]
			var item := _populate_proc_item(parent_item, proc)
			nodes_by_pid[pid] = item
			shown += 1
	else:
		for proc in procs:
			var pname := str(proc.get("name", ""))
			var ep := str(proc.get("exe_path", ""))
			var pid := int(proc.get("pid", 0))
			if not query.is_empty() and not pname.to_lower().contains(query) and not ep.to_lower().contains(query) and not str(pid).contains(query):
				continue
			_populate_proc_item(root, proc)
			shown += 1
			if shown >= 280:
				break

func _populate_proc_item(parent: TreeItem, proc: Dictionary) -> TreeItem:
	var pid := int(proc.get("pid", 0))
	var cpu := float(proc.get("cpu_percent", 0.0))
	var mem_mib := float(proc.get("memory_bytes", 0)) / 1048576.0
	var io_r := float(proc.get("io_read_bytes_per_sec", 0)) / 1024.0
	var io_w := float(proc.get("io_write_bytes_per_sec", 0)) / 1024.0
	var thr := int(proc.get("thread_count", 0))
	var hnd := int(proc.get("handle_count", 0))
	var ep := str(proc.get("exe_path", ""))

	var item := process_tree.create_item(parent)
	item.set_text(0, str(proc.get("name", "")))
	if not ep.is_empty() and _icon_textures.has(ep):
		item.set_icon(0, _icon_textures[ep])
		item.set_icon_max_width(0, 20)
	item.set_text(1, str(pid))
	item.set_text(2, "%.1f%%" % cpu)
	item.set_text(3, "%.1f MiB" % mem_mib)
	item.set_text(4, "R%.0f / W%.0f K" % [io_r, io_w])
	item.set_text(5, "%d / %d" % [thr, hnd])
	item.set_text(6, str(proc.get("status", "")))
	item.set_text(7, MarzannaGameLoop.classify_spirit(cpu, mem_mib))
	item.set_metadata(0, proc)

	if str(proc.get("status", "")) == "Frozen":
		item.set_custom_color(0, Color(0.42, 0.88, 1.0))
		item.set_custom_color(6, Color(0.42, 0.88, 1.0))
	elif cpu >= 30.0:
		item.set_custom_color(2, Color(0.98, 0.42, 0.24))

	if pid == _selected_pid:
		item.select(0)
	return item

func _inspect_selected_process() -> void:
	if _selected_pid <= 0:
		return
	var raw := bridge.fetch_process_details_json(_selected_pid)
	if raw.is_empty():
		return
	var parsed = JSON.parse_string(raw)
	if typeof(parsed) != TYPE_DICTIONARY or parsed.get("type", "") != "ProcessDetails":
		return
	var d: Dictionary = parsed.get("payload", {})

	proc_inspector.text = "[b]%s[/b] (PID %d • %s • %s • Integrity: %s • User: %s)\n[b]Command Line:[/b] %s\n[b]Priority:[/b] %s  |  [b]Affinity:[/b] 0x%X (Sys 0x%X)  |  [b]GDI/USER:[/b] %d / %d  |  [b]Handles:[/b] %d  |  [b]Private:[/b] %.1f MiB  |  [b]Peak WS:[/b] %.1f MiB" % [
		str(d.get("name", "")),
		int(d.get("pid", 0)),
		str(d.get("arch", "?")),
		"Elevated" if bool(d.get("elevated", false)) else "Standard",
		str(d.get("integrity_level", "-")),
		str(d.get("user_name", "-")),
		str(d.get("command_line", "-")),
		str(d.get("priority_label", "-")),
		int(d.get("affinity_mask", 0)),
		int(d.get("system_affinity_mask", 0)),
		int(d.get("gdi_objects", 0)),
		int(d.get("user_objects", 0)),
		int(d.get("handle_count", 0)),
		float(d.get("private_bytes", 0)) / 1048576.0,
		float(d.get("peak_working_set_bytes", 0)) / 1048576.0,
	]

	modules_tree.clear()
	var mroot := modules_tree.create_item()
	for m in d.get("modules", []):
		var mi := modules_tree.create_item(mroot)
		mi.set_text(0, str(m.get("name", "")))
		mi.set_text(1, "%.0f KiB" % (float(m.get("size_bytes", 0)) / 1024.0))
		mi.set_text(2, str(m.get("base_addr", "")))
		mi.set_text(3, str(m.get("path", "")))

	handles_tree.clear()
	var hroot := handles_tree.create_item()
	for h in d.get("handle_breakdown", []):
		var hi := handles_tree.create_item(hroot)
		hi.set_text(0, str(h.get("type_name", "")))
		hi.set_text(1, str(h.get("type_index", 0)))
		hi.set_text(2, str(h.get("count", 0)))

	proc_sockets_tree.clear()
	var psroot := proc_sockets_tree.create_item()
	for s in d.get("sockets", []):
		var si := proc_sockets_tree.create_item(psroot)
		si.set_text(0, str(s.get("protocol", "")))
		si.set_text(1, str(s.get("local_addr", "")))
		si.set_text(2, str(s.get("remote_addr", "")))
		si.set_text(3, str(s.get("state", "")))
	for t in d.get("threads", []):
		var ti := proc_sockets_tree.create_item(psroot)
		ti.set_text(0, "Thread")
		ti.set_text(1, "TID %d" % int(t.get("tid", 0)))
		ti.set_text(2, "Base Pri %d" % int(t.get("base_priority", 0)))
		ti.set_text(3, "Active")

func _render_system_info() -> void:
	var info: Dictionary = _last_snapshot.get("system_info", {})
	var perf: Dictionary = _last_snapshot.get("perf", {})
	var temp_str := ("%.1f °C" % float(info["thermal_c"])) if info.get("thermal_c", null) != null else "Unavailable (sensor not exposed)"
	var lines := PackedStringArray([
		"[b]Windows Host & Firmware Relic (Marzanna v%s)[/b]" % _app_version,
		"• Hostname: %s  |  Firmware: %s  |  Power: %s" % [str(info.get("hostname", "-")), str(info.get("firmware_type", "-")), str(info.get("power_source", "-"))],
		"• OS: %s %s (Build %s, %s)" % [str(info.get("os_name", "-")), str(info.get("os_version", "")), str(info.get("os_build", "")), str(info.get("kernel_version", ""))],
		"• Motherboard: %s %s  |  BIOS: %s" % [str(info.get("motherboard_vendor", "-")), str(info.get("motherboard_product", "-")), str(info.get("bios_version", "-"))],
		"• CPU: %s (%d physical / %d logical, Base %d MHz, Live %d MHz)" % [str(info.get("cpu_brand", "-")), int(info.get("physical_cores", 0)), int(info.get("logical_cores", 0)), int(info.get("cpu_base_mhz", 0)), int(perf.get("cpu_freq_mhz", 0))],
		"• ACPI Thermal Zone: %s  |  Uptime: %s" % [temp_str, _format_uptime(int(info.get("uptime_secs", 0)))],
		"• Memory: %.2f GiB RAM  |  Commit: %.2f / %.2f GiB  |  Kernel Pool: %.0f / %.0f MiB" % [float(info.get("total_memory_bytes", 0)) / 1073741824.0, float(perf.get("commit_used_bytes", 0)) / 1073741824.0, float(perf.get("commit_limit_bytes", 0)) / 1073741824.0, float(perf.get("kernel_paged_bytes", 0)) / 1048576.0, float(perf.get("kernel_nonpaged_bytes", 0)) / 1048576.0],
		"",
		"[b]DXGI GPU Shrines[/b]",
	])
	for g in perf.get("gpus", []):
		var vu = g.get("memory_used_bytes", null)
		var vt = g.get("memory_total_bytes", null)
		var vram := "%.2f / %.2f GiB" % [float(vu) / 1073741824.0, float(vt) / 1073741824.0] if (vu != null and vt != null) else "?"
		lines.append("• %s (%s) — %s • VRAM %s • Load %.0f%%" % [str(g.get("name", "")), str(g.get("vendor", "")), str(g.get("pci", "")), vram, float(g.get("utilization_percent", 0.0))])
	lines.append("")
	lines.append("[b]Storage Realms[/b]")
	for d in _last_snapshot.get("disks", []):
		lines.append("• %s (%s, %s, %s) — %.1f / %.1f GiB free" % [str(d.get("mount_point", "")), str(d.get("name", "")), str(d.get("file_system", "")), str(d.get("drive_type", "")), float(d.get("available_bytes", 0)) / 1073741824.0, float(d.get("total_bytes", 0)) / 1073741824.0])
	lines.append("")
	lines.append("[b]Network Conduits[/b]")
	for n in _last_snapshot.get("networks", []):
		lines.append("• %s (%s, %s, %d Mbps) — %s — Total RX %.1f MiB / TX %.1f MiB" % [str(n.get("name", "")), str(n.get("oper_status", "")), str(n.get("ipv4", "")), int(n.get("link_speed_mbps", 0)), str(n.get("description", "")), float(n.get("total_rx_bytes", 0)) / 1048576.0, float(n.get("total_tx_bytes", 0)) / 1048576.0])
	sys_info_text.text = "\n".join(lines)

func _refresh_wardens() -> void:
	if not bridge.is_daemon_connected() and not bridge.connect_daemon():
		return
	var raw := bridge.fetch_services_and_net_json()
	if not raw.is_empty():
		var parsed = JSON.parse_string(raw)
		if typeof(parsed) == TYPE_DICTIONARY and parsed.get("type", "") == "ServicesAndNet":
			_last_services_net = parsed.get("payload", {})
			_render_services_startup_sockets()

	var rules_raw := bridge.fetch_rules_json()
	if not rules_raw.is_empty():
		var rp = JSON.parse_string(rules_raw)
		if typeof(rp) == TYPE_DICTIONARY and rp.get("type", "") == "Rules":
			_last_rules = rp.get("payload", [])
			_render_rules_tree()

func _render_services_startup_sockets() -> void:
	var filter := svc_filter.text.strip_edges().to_lower()
	services_tree.clear()
	var s_root := services_tree.create_item()
	var s_shown := 0
	for svc in _last_services_net.get("services", []):
		var dname := str(svc.get("display_name", ""))
		var sname := str(svc.get("name", ""))
		if not filter.is_empty() and not dname.to_lower().contains(filter) and not sname.to_lower().contains(filter):
			continue
		var item := services_tree.create_item(s_root)
		item.set_text(0, dname)
		item.set_text(1, sname)
		item.set_text(2, str(svc.get("state", "")))
		item.set_text(3, str(svc.get("start_type", "")))
		item.set_text(4, str(svc.get("pid", "-")) if svc.get("pid", null) != null else "-")
		item.set_text(5, str(svc.get("account", "")))
		item.set_metadata(0, sname)
		s_shown += 1
		if s_shown >= 300:
			break

	startup_tree.clear()
	var st_root := startup_tree.create_item()
	for entry in _last_services_net.get("startup_apps", []):
		var ename := str(entry.get("name", ""))
		var cmd := str(entry.get("command", ""))
		if not filter.is_empty() and not ename.to_lower().contains(filter) and not cmd.to_lower().contains(filter):
			continue
		var item := startup_tree.create_item(st_root)
		item.set_text(0, ename)
		item.set_text(1, str(entry.get("scope", "")))
		item.set_text(2, str(entry.get("location", "")))
		item.set_text(3, cmd)

	sockets_tree.clear()
	var sk_root := sockets_tree.create_item()
	var sk_shown := 0
	for sock in _last_services_net.get("sockets", []):
		var pname := str(sock.get("process_name", ""))
		var laddr := str(sock.get("local_addr", ""))
		var raddr := str(sock.get("remote_addr", ""))
		var spid := str(sock.get("pid", 0))
		if not filter.is_empty() and not pname.to_lower().contains(filter) and not laddr.contains(filter) and not raddr.contains(filter) and not spid.contains(filter):
			continue
		var item := sockets_tree.create_item(sk_root)
		item.set_text(0, str(sock.get("protocol", "")))
		item.set_text(1, laddr)
		item.set_text(2, raddr)
		item.set_text(3, str(sock.get("state", "")))
		item.set_text(4, spid)
		item.set_text(5, pname)
		sk_shown += 1
		if sk_shown >= 350:
			break

func _render_rules_tree() -> void:
	rules_tree.clear()
	var root := rules_tree.create_item()
	for rule in _last_rules:
		var item := rules_tree.create_item(root)
		item.set_text(0, str(rule.get("name", "")))
		item.set_text(1, str(rule.get("process_pattern", "")))
		var cond = rule.get("condition", {})
		var cond_str := ""
		if typeof(cond) == TYPE_DICTIONARY:
			if cond.has("CpuAbovePercent"):
				cond_str = "CPU >= %.0f%%" % float(cond["CpuAbovePercent"])
			elif cond.has("MemoryAboveMiB"):
				cond_str = "RAM >= %d MiB" % int(cond["MemoryAboveMiB"])
		item.set_text(2, cond_str)
		item.set_text(3, str(rule.get("action", "")))
		item.set_metadata(0, str(rule.get("id", "")))

func _render_ward_events() -> void:
	var lines := PackedStringArray(["[b]Triggered Ward Events[/b]"])
	for ev in _last_snapshot.get("recent_rule_events", []):
		lines.append("• [%s] %s" % [str(ev.get("rule_name", "")), str(ev.get("detail", ""))])
	ward_events_text.text = "\n".join(lines)

func _update_window_buttons() -> void:
	win60_btn.modulate = Color(1.2, 1.3, 1.4) if _history_window == 60 else Color(0.75, 0.82, 0.9)
	win300_btn.modulate = Color(1.2, 1.3, 1.4) if _history_window == 300 else Color(0.75, 0.82, 0.9)
	win1800_btn.modulate = Color(1.2, 1.3, 1.4) if _history_window == 1800 else Color(0.75, 0.82, 0.9)

func _format_uptime(secs: int) -> String:
	var d := secs / 86400
	var h := (secs % 86400) / 3600
	var m := (secs % 3600) / 60
	var s := secs % 60
	if d > 0:
		return "%dd %02dh %02dm" % [d, h, m]
	return "%02d:%02d:%02d" % [h, m, s]

# --- Auto-Updater (Herald of Renewal) ---

func _on_update_button_pressed() -> void:
	sound.play_tab()
	update_dialog.popup_centered()
	_on_check_updates_now_pressed()

func _on_check_updates_now_pressed() -> void:
	update_status_label.text = "Consulting GitHub Solstice Oracle (v%s)..." % _app_version
	var ok_btn := update_dialog.get_ok_button()
	ok_btn.disabled = true
	var raw := bridge.check_for_updates_json()
	if raw.is_empty():
		update_status_label.text = "Could not query daemon for updates."
		return
	var parsed = JSON.parse_string(raw)
	if typeof(parsed) != TYPE_DICTIONARY or parsed.get("type", "") != "UpdateCheck":
		update_status_label.text = "Unexpected response from daemon."
		return
	_last_update_info = parsed.get("payload", {})
	var err_val: Variant = _last_update_info.get("error", null)
	if err_val != null and not str(err_val).is_empty():
		update_status_label.text = "Oracle Notice: %s" % str(err_val)
		update_notes_text.text = "Repository: https://github.com/indoctrinatedrecluse/Marzanna/releases"
		return

	var latest := str(_last_update_info.get("latest_version", _app_version))
	var avail := bool(_last_update_info.get("update_available", false))
	var notes := str(_last_update_info.get("release_notes", ""))
	if avail:
		update_status_label.text = "New Prophecy Ready: %s (Current v%s)" % [latest, _app_version]
		update_btn.text = "Update %s!" % latest
		ok_btn.disabled = str(_last_update_info.get("download_url", "")).is_empty()
	else:
		update_status_label.text = "Sanctum is Up to Date (Current v%s • Latest %s)" % [_app_version, latest]
	update_notes_text.text = notes if not notes.is_empty() else "Release URL: %s" % str(_last_update_info.get("release_url", ""))

func _on_update_dialog_confirmed() -> void:
	var dl_url := str(_last_update_info.get("download_url", ""))
	var asset_name := str(_last_update_info.get("asset_name", ""))
	if dl_url.is_empty():
		return
	status_label.text = "Downloading Prophecy of Renewal..."
	var res := bridge.apply_update(dl_url, asset_name)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_purge_wave()
		vfx.spawn_purge_wave(get_viewport_rect().size * 0.5, "RENEWING SANCTUM...")
		await get_tree().create_timer(1.2).timeout
		get_tree().quit()

# --- Combat Ability Bar Handlers ---

func _active_target_proc() -> Dictionary:
	return _selected_proc if _selected_pid > 0 else _boss_proc

func _on_skill_ward_pressed() -> void:
	var chk := _game.can_cast("ward_strike", 12.0)
	if not bool(chk["ok"]):
		status_label.text = str(chk["reason"])
		sound.play_alert()
		return
	_game.consume_ability("ward_strike", 12.0, 3.0)
	_game._bump_combo()
	var dmg_res := _game.damage_raid_boss(36.0, "Ward Strike")
	var dmg := float(dmg_res["damage"])
	var lbl := ("CRIT! -%.0f HP" % dmg) if bool(dmg_res["crit"]) else ("WARD STRIKE -%.0f" % dmg)
	sound.play_freeze()
	vfx.spawn_freeze_burst(boss_bar.global_position + boss_bar.size * 0.5, lbl)
	_flush_announcements()
	_render_combat_bar()
	_render_header()

func _on_skill_frost_pressed() -> void:
	var tgt := _active_target_proc()
	if tgt.is_empty():
		status_label.text = "No target spirit to freeze"
		return
	var chk := _game.can_cast("frost_lance", 15.0)
	if not bool(chk["ok"]):
		status_label.text = str(chk["reason"])
		sound.play_alert()
		return
	var pid := int(tgt.get("pid", 0))
	var res := bridge.suspend_process(pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		_game.consume_ability("frost_lance", 15.0, 6.0)
		sound.play_freeze()
		var reward := _game.record_freeze(str(tgt.get("name", "")), pid, true, float(tgt.get("cpu_percent", 0.0)), float(tgt.get("memory_bytes", 0)) / 1048576.0)
		vfx.spawn_freeze_burst(boss_bar.global_position + boss_bar.size * 0.5, "FROST LANCE! +%d ISKRY" % reward)
		_flush_announcements()
		_refresh_telemetry()

func _on_skill_perun_pressed() -> void:
	var tgt := _active_target_proc()
	if tgt.is_empty():
		status_label.text = "No target spirit to throttle"
		return
	var chk := _game.can_cast("perun_bolt", 10.0)
	if not bool(chk["ok"]):
		status_label.text = str(chk["reason"])
		sound.play_alert()
		return
	var pid := int(tgt.get("pid", 0))
	var res := bridge.set_os_process_priority(pid, "below_normal")
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		_game.consume_ability("perun_bolt", 10.0, 4.0)
		sound.play_tab()
		var reward := _game.record_throttle(str(tgt.get("name", "")), pid)
		vfx.spawn_exorcise_burst(boss_bar.global_position + boss_bar.size * 0.5, "PERUN BOLT! +%d ISKRY" % reward)
		_flush_announcements()
		_render_combat_bar()
		_render_header()

func _on_skill_pyre_pressed() -> void:
	var tgt := _active_target_proc()
	if tgt.is_empty():
		status_label.text = "No target spirit to exorcise"
		return
	var chk := _game.can_cast("cleansing_pyre", 25.0)
	if not bool(chk["ok"]):
		status_label.text = str(chk["reason"])
		sound.play_alert()
		return
	var pid := int(tgt.get("pid", 0))
	var res := bridge.kill_process(pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		_game.consume_ability("cleansing_pyre", 25.0, 8.0)
		sound.play_exorcise()
		_shake_strength = 9.0
		var reward := _game.record_exorcism(str(tgt.get("name", "")), pid, float(tgt.get("cpu_percent", 0.0)), true, float(tgt.get("memory_bytes", 0)) / 1048576.0)
		vfx.spawn_exorcise_burst(boss_bar.global_position + boss_bar.size * 0.5, "PYRE! +%d ISKRY" % reward)
		_flush_announcements()
		_refresh_telemetry()

func _on_skill_nova_pressed() -> void:
	var chk := _game.can_cast("solstice_nova", 50.0)
	if not bool(chk["ok"]):
		status_label.text = str(chk["reason"])
		sound.play_alert()
		return
	var res := bridge.trim_working_sets()
	var msg := str(res.get("message", ""))
	status_label.text = msg
	if bool(res.get("ok", false)):
		_game.consume_ability("solstice_nova", 50.0, 18.0)
		sound.play_purge_wave()
		_shake_strength = 6.5
		_game.record_purge_cast(msg)
		vfx.spawn_purge_wave(get_viewport_rect().size * 0.5, "SOLSTICE NOVA!")
		_flush_announcements()
		_refresh_telemetry()

# --- Other Signals ---

func _on_quick_peek_pressed() -> void:
	sound.play_tab()
	if not bridge.summon_quick_peek():
		status_label.text = "marzanna-peek.exe not built next to daemon"

func _on_bless_button_pressed() -> void:
	var res := _game.invoke_sanctum_blessing()
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_freeze()
		_bless_flash = 1.0
		var shrine_center := portrait_shrine.global_position + portrait_shrine.size * 0.5
		vfx.spawn_blessing_halo(shrine_center, "+6 ISKRY!")
		_flush_announcements()
		_render_header()
		_render_combat_bar()
		_render_performance_tab()

func _on_talisman_btn_pressed(talisman_id: String) -> void:
	var res := _game.craft_or_toggle_talisman(talisman_id)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_level_up()
		vfx.spawn_blessing_halo(get_viewport_rect().size * 0.5, str(res.get("message", "")))
		_render_grimoire_tab()
		_render_header()
		_render_combat_bar()
	else:
		sound.play_alert()

func _on_altar_toggle_toggled(toggled_on: bool) -> void:
	sound.play_tab()
	altar_theater.visible = toggled_on
	altar_toggle_btn.text = "Altar Theater: ON" if toggled_on else "Altar Theater: OFF"

func _on_tabs_tab_changed(tab: int) -> void:
	sound.play_tab()
	if tab == 1:
		_render_processes()
	elif tab == 2:
		_render_grimoire_tab()
	elif tab == 3:
		_render_system_info()
	elif tab == 4:
		_refresh_wardens()

func _on_mute_button_toggled(toggled_on: bool) -> void:
	sound.set_muted(toggled_on)
	mute_btn.text = "Audio: Muted" if toggled_on else "Audio: Winter"

func _on_metric_selected(mode_idx: int) -> void:
	sound.play_tab()
	_perf_mode = mode_idx
	_render_performance_tab()

func _on_window_selected(seconds: int) -> void:
	sound.play_tab()
	_history_window = seconds
	_update_window_buttons()
	_refresh_telemetry()

func _on_purge_top_hog_pressed() -> void:
	var procs: Array = _last_snapshot.get("processes", [])
	for p in procs:
		var pid := int(p.get("pid", 0))
		if pid > 4 and pid != OS.get_process_id() and str(p.get("status", "")) != "Frozen":
			var res := bridge.suspend_process(pid)
			status_label.text = str(res.get("message", ""))
			if bool(res.get("ok", false)):
				sound.play_freeze()
				var reward := _game.record_freeze(str(p.get("name", "")), pid, false, float(p.get("cpu_percent", 0.0)), float(p.get("memory_bytes", 0)) / 1048576.0)
				vfx.spawn_freeze_burst(get_viewport_rect().size * 0.5, "FROZEN! +%d ISKRY" % reward)
				_flush_announcements()
				_render_header()
				_render_combat_bar()
				_render_performance_tab()
			break

func _on_rite_purge_pressed() -> void:
	if not _game.spend_sparks(25):
		status_label.text = "Need 25 Iskry to cast Rite of Purging"
		sound.play_alert()
		return
	var res := bridge.trim_working_sets()
	var msg := str(res.get("message", ""))
	status_label.text = msg
	if bool(res.get("ok", false)):
		sound.play_purge_wave()
		_shake_strength = 5.0
		_game.record_purge_cast(msg)
		vfx.spawn_purge_wave(get_viewport_rect().size * 0.5, "RAM PURGED!")
		_flush_announcements()
		_refresh_telemetry()

func _on_rite_focus_pressed() -> void:
	if _selected_pid <= 0:
		status_label.text = "Select a spirit in Processes tab first!"
		return
	if not _game.spend_sparks(20):
		status_label.text = "Need 20 Iskry to cast Rite of Focus"
		sound.play_alert()
		return
	var res := bridge.set_os_process_priority(_selected_pid, "high")
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_level_up()
		vfx.spawn_blessing_halo(get_viewport_rect().size * 0.5, "FOCUS HIGH!")
		_render_header()

func _on_rite_thaw_all_pressed() -> void:
	var res := bridge.thaw_all_frozen()
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_thaw()
		vfx.spawn_purge_wave(get_viewport_rect().size * 0.5, "ALL SPIRITS THAWED")
		_refresh_telemetry()

func _on_aura_btn_pressed(aura_id: String) -> void:
	var res := _game.select_or_unlock_aura(aura_id)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_level_up()
		_bless_flash = 1.0
		_apply_aura_visuals()
		vfx.spawn_blessing_halo(get_viewport_rect().size * 0.5, str(res.get("message", "")))
		_render_header()
	else:
		sound.play_alert()

func _on_process_tree_item_selected() -> void:
	var item := process_tree.get_selected()
	if item:
		_selected_proc = item.get_metadata(0)
		_selected_pid = int(_selected_proc.get("pid", -1))
		_inspect_selected_process()
		_render_combat_bar()

func _on_search_box_text_changed(_t: String) -> void:
	_render_processes()

func _on_tree_toggle_toggled(_t: bool) -> void:
	sound.play_tab()
	_render_processes()

func _on_sort_option_item_selected(_idx: int) -> void:
	_render_processes()

func _on_freeze_button_pressed() -> void:
	if _selected_pid <= 0:
		return
	var res := bridge.suspend_process(_selected_pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_freeze()
		var reward := _game.record_freeze(str(_selected_proc.get("name", "Spirit")), _selected_pid, false, float(_selected_proc.get("cpu_percent", 0.0)), float(_selected_proc.get("memory_bytes", 0)) / 1048576.0)
		vfx.spawn_freeze_burst(get_viewport().get_mouse_position(), "FROZEN! +%d ISKRY" % reward)
		_flush_announcements()
		_render_header()
		_refresh_telemetry()

func _on_thaw_button_pressed() -> void:
	if _selected_pid <= 0:
		return
	var res := bridge.resume_process(_selected_pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_thaw()
		_game.record_thaw(str(_selected_proc.get("name", "Spirit")), _selected_pid)
		vfx.spawn_floating_text(get_viewport().get_mouse_position(), "THAWED!", Color(0.55, 0.95, 0.85))
		_refresh_telemetry()

func _on_exorcise_button_pressed() -> void:
	if _selected_pid <= 0:
		return
	var res := bridge.kill_process(_selected_pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_exorcise()
		_shake_strength = 7.0
		var reward := _game.record_exorcism(str(_selected_proc.get("name", "Spirit")), _selected_pid, float(_selected_proc.get("cpu_percent", 0.0)), false, float(_selected_proc.get("memory_bytes", 0)) / 1048576.0)
		vfx.spawn_exorcise_burst(get_viewport().get_mouse_position(), "EXORCISED! +%d ISKRY" % reward)
		_flush_announcements()
		_render_header()
		_refresh_telemetry()

func _on_kill_tree_button_pressed() -> void:
	if _selected_pid <= 0:
		return
	var res := bridge.kill_process_tree(_selected_pid)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_exorcise()
		_shake_strength = 9.5
		var reward := _game.record_exorcism(str(_selected_proc.get("name", "Bloodline")), _selected_pid, float(_selected_proc.get("cpu_percent", 0.0)), true, float(_selected_proc.get("memory_bytes", 0)) / 1048576.0)
		vfx.spawn_exorcise_burst(get_viewport().get_mouse_position(), "BLOODLINE BANISHED! +%d ISKRY" % reward)
		_flush_announcements()
		_render_header()
		_refresh_telemetry()

func _on_apply_priority_pressed() -> void:
	if _selected_pid <= 0:
		return
	var names := ["idle", "below_normal", "normal", "above_normal", "high", "realtime"]
	var pname: String = names[clampi(priority_option.selected, 0, names.size() - 1)]
	var res := bridge.set_os_process_priority(_selected_pid, pname)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_tab()
		_inspect_selected_process()

func _on_affinity_button_pressed() -> void:
	if _selected_pid <= 0:
		return
	_affinity_target_pid = _selected_pid
	var info: Dictionary = _last_snapshot.get("system_info", {})
	var logical := clampi(int(info.get("logical_cores", 8)), 1, 64)
	var cur_mask := int(_selected_proc.get("affinity_mask", 0))
	if cur_mask == 0:
		cur_mask = (1 << logical) - 1 if logical < 63 else -1

	for child in core_grid.get_children():
		child.queue_free()
	_affinity_boxes.clear()

	core_grid.columns = 4 if logical <= 16 else 8
	affinity_info.text = "Bind %s (PID %d) to logical cores:" % [str(_selected_proc.get("name", "")), _affinity_target_pid]
	for i in range(logical):
		var cb := CheckBox.new()
		cb.text = "CPU %d" % i
		cb.button_pressed = ((cur_mask >> i) & 1) == 1
		core_grid.add_child(cb)
		_affinity_boxes.append(cb)
	affinity_dialog.popup_centered()

func _on_affinity_preset_all() -> void:
	for cb in _affinity_boxes:
		cb.button_pressed = true

func _on_affinity_preset_even() -> void:
	for i in range(_affinity_boxes.size()):
		_affinity_boxes[i].button_pressed = (i % 2) == 0

func _on_affinity_preset_odd() -> void:
	for i in range(_affinity_boxes.size()):
		_affinity_boxes[i].button_pressed = (i % 2) == 1

func _on_affinity_dialog_confirmed() -> void:
	if _affinity_target_pid <= 0:
		return
	var mask: int = 0
	for i in range(_affinity_boxes.size()):
		if _affinity_boxes[i].button_pressed:
			mask |= (1 << i)
	if mask == 0:
		status_label.text = "Select at least one core"
		return
	var res := bridge.set_process_affinity(_affinity_target_pid, mask)
	status_label.text = str(res.get("message", ""))
	if bool(res.get("ok", false)):
		sound.play_freeze()
		_game.record_affinity_bind(str(_selected_proc.get("name", "Spirit")), _affinity_target_pid, mask)
		vfx.spawn_freeze_burst(get_viewport_rect().size * 0.5, "RUNES BOUND! +6 ISKRY")
		_flush_announcements()
		_render_header()
		_inspect_selected_process()

func _on_open_folder_pressed() -> void:
	var ep := str(_selected_proc.get("exe_path", ""))
	if not ep.is_empty():
		OS.shell_show_in_file_manager(ep, true)

func _on_svc_filter_text_changed(_t: String) -> void:
	_render_services_startup_sockets()

func _on_services_tree_item_selected() -> void:
	var item := services_tree.get_selected()
	if item:
		_selected_service = str(item.get_metadata(0))

func _on_start_svc_pressed() -> void:
	if not _selected_service.is_empty():
		var res := bridge.control_service(_selected_service, true)
		status_label.text = str(res.get("message", ""))
		_refresh_wardens()

func _on_stop_svc_pressed() -> void:
	if not _selected_service.is_empty():
		var res := bridge.control_service(_selected_service, false)
		status_label.text = str(res.get("message", ""))
		_refresh_wardens()

func _on_refresh_wardens_pressed() -> void:
	sound.play_tab()
	_refresh_wardens()

func _on_add_rule_pressed() -> void:
	var pat := rule_pattern_edit.text.strip_edges()
	if pat.is_empty():
		return
	var cond := {"CpuAbovePercent": rule_thresh_spin.value} if rule_cond_option.selected == 0 else {"MemoryAboveMiB": int(rule_thresh_spin.value)}
	var actions := ["Alert", "Freeze", "Exorcise"]
	var act: String = actions[clampi(rule_action_option.selected, 0, 2)]
	var rule := {
		"id": "ward_%d" % Time.get_ticks_msec(),
		"name": "Ward %s" % pat,
		"process_pattern": pat,
		"enabled": true,
		"condition": cond,
		"action": act,
	}
	var res := bridge.upsert_rule_json(JSON.stringify(rule))
	status_label.text = str(res.get("message", ""))
	sound.play_freeze()
	_game.record_ward_inscribed(pat)
	_flush_announcements()
	rule_pattern_edit.clear()
	_refresh_wardens()

func _on_delete_rule_pressed() -> void:
	var item := rules_tree.get_selected()
	if item:
		var res := bridge.delete_rule(str(item.get_metadata(0)))
		status_label.text = str(res.get("message", ""))
		_refresh_wardens()
