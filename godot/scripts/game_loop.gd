class_name MarzannaGameLoop
extends RefCounted

## Slavic mythology Hearth-Defense RPG, Raid Combat, Rune Forge, Bestiary, Hunts, and Auras.

const SAVE_PATH := "user://marzanna_save.json"

const AURAS := {
	"frost": {
		"name": "Frostbound Cyan",
		"cost": 0,
		"primary": Color(0.36, 0.88, 1.0),
		"aurora": Color(0.08, 0.26, 0.40),
		"ember": Color(0.98, 0.34, 0.16),
	},
	"perun": {
		"name": "Perun Storm Violet",
		"cost": 40,
		"primary": Color(0.68, 0.52, 1.0),
		"aurora": Color(0.18, 0.12, 0.38),
		"ember": Color(1.0, 0.42, 0.72),
	},
	"svarog": {
		"name": "Svarog Hearth Gold",
		"cost": 75,
		"primary": Color(1.0, 0.78, 0.30),
		"aurora": Color(0.28, 0.16, 0.06),
		"ember": Color(1.0, 0.34, 0.14),
	},
	"morana": {
		"name": "Morana Blood Moon",
		"cost": 120,
		"primary": Color(1.0, 0.32, 0.44),
		"aurora": Color(0.30, 0.06, 0.12),
		"ember": Color(1.0, 0.58, 0.22),
	},
}

const TALISMAN_DEFS := [
	{"id": "iron_hearth", "name": "Iron Hearth Talisman", "cost": 35, "desc": "+40 Max Shield & +2.0 Shield/s"},
	{"id": "swift_frost", "name": "Sigil of Swift Frost", "cost": 45, "desc": "-35% Ability CDs & +12s Combo Fuse"},
	{"id": "veles_fang", "name": "Fang of Veles", "cost": 60, "desc": "+40% Iskry & 25% Crit Chance (2x)"},
	{"id": "perun_core", "name": "Perun's Storm-Core", "cost": 80, "desc": "+40% Strike Dmg & +35% Focus Regen"},
	{"id": "solstice_crown", "name": "Crown of Solstice", "cost": 110, "desc": "Auto-Ward Pulse (15s) & +1 Base Combo"},
]

const RELIC_DEFS := [
	{"id": "frost_shackle", "name": "Frost-Shackle of Veles", "desc": "Freeze a runaway spirit"},
	{"id": "ash_ember", "name": "Ember of Svarog", "desc": "Exorcise a spirit in fire & frost"},
	{"id": "rune_astrolabe", "name": "Astrolabe of Perun", "desc": "Carve CPU core affinity runes"},
	{"id": "purge_chalice", "name": "Chalice of Thaw", "desc": "Cast Rite of Purging (RAM Trim)"},
	{"id": "raid_slayer", "name": "Bane of the Strzyga", "desc": "Defeat 3 Raid Boss waves"},
	{"id": "solstice_crown", "name": "Solstice Crown", "desc": "Reach 300 Sława (Pogromca Zamieci)"},
]

const RAID_BOSS_NAMES := [
	"Leszy of Stagnant Pages",
	"Strzyga of Endless Loops",
	"Czart of Whispering Ports",
	"Bies of Broken Threads",
	"Morana's Frost Shadow",
	"Veles's Iron Leviathan",
]

var sparks: int = 40
var renown: int = 0
var stability_streak_secs: int = 0
var calm_trial_secs: int = 0
var exorcisms: int = 0
var freezes: int = 0
var affinity_binds: int = 0
var wards_inscribed: int = 0
var purges_cast: int = 0
var blessings_used: int = 0
var last_blessing_msec: int = -60000

# RPG Combat & Hearth Defense state
var hearth_shield: float = 100.0
var frost_focus: float = 85.0
var solstice_charge: float = 25.0
var combo_count: int = 0
var combo_timer: float = 0.0
var best_combo: int = 1
var raid_wave: int = 1
var boss_hp: float = 140.0
var boss_max_hp: float = 140.0
var bosses_defeated: int = 0
var cooldowns: Dictionary = {} # ability_id -> remaining_secs
var _crown_pulse_acc: float = 0.0

# Progression & Forge
var active_aura: String = "frost"
var unlocked_auras: Array[String] = ["frost"]
var crafted_talismans: Array[String] = []
var equipped_talismans: Array[String] = []
var unlocked_relics: Array[String] = []
var completed_trials: Array[String] = []
var pending_announcements: Array[Dictionary] = []

# Bestiary & Dynamic Hunts
var bestiary: Dictionary = {
	"strzyga": 0,
	"bies": 0,
	"duch": 0,
	"iskierka": 0,
	"top_foe": "None",
	"top_foe_cpu": 0.0,
}
var hunt_kind: int = 0
var hunt_progress: int = 0
var hunt_goal: int = 2
var hunts_completed: int = 0

var season_name: String = "Przedwiośnie"
var season_subtitle: String = "Thaw • Hearth Calm"
var season_color: Color = Color(0.45, 0.94, 0.78)
var blizzard_intensity: float = 0.15

var chronicle: Array[String] = []
var _last_rank_title: String = ""
var _rng := RandomNumberGenerator.new()

func _init() -> void:
	_rng.randomize()
	load_state()
	_last_rank_title = get_rank_title()
	_sync_boss_stats()

func get_max_shield() -> float:
	return 140.0 if ("iron_hearth" in equipped_talismans) else 100.0

func get_max_combo_time() -> float:
	return 37.0 if ("swift_frost" in equipped_talismans) else 25.0

func get_combo_multiplier() -> float:
	var eff := combo_count + (1 if ("solstice_crown" in equipped_talismans) else 0)
	return 1.0 + minf(float(eff), 10.0) * 0.25

func get_aura_palette() -> Dictionary:
	return AURAS.get(active_aura, AURAS["frost"])

func get_raid_boss_name() -> String:
	return RAID_BOSS_NAMES[(raid_wave - 1) % RAID_BOSS_NAMES.size()]

func tick_realtime(delta: float) -> void:
	for k in cooldowns.keys():
		var rem := float(cooldowns[k]) - delta
		if rem <= 0.0:
			cooldowns.erase(k)
		else:
			cooldowns[k] = rem

	if combo_timer > 0.0:
		combo_timer = maxf(combo_timer - delta, 0.0)
		if combo_timer <= 0.0:
			combo_count = 0

func update_telemetry(cpu_pct: float, mem_ratio: float, delta_secs: float = 1.0) -> void:
	var stress := maxf(cpu_pct / 100.0, mem_ratio)
	blizzard_intensity = clampf(stress, 0.05, 1.0)

	var max_sh := get_max_shield()
	var regen_mult := 1.35 if ("perun_core" in equipped_talismans) else 1.0

	if cpu_pct >= 80.0 or mem_ratio >= 0.88:
		season_name = "Gniew Marzanny"
		season_subtitle = "Wrath • Purge Biesy!"
		season_color = Color(0.98, 0.36, 0.22)
		stability_streak_secs = 0
		hearth_shield = maxf(hearth_shield - 4.5 * delta_secs, 0.0)
		frost_focus = minf(frost_focus + 1.5 * regen_mult * delta_secs, 100.0)
	elif cpu_pct >= 55.0 or mem_ratio >= 0.76:
		season_name = "Zamieć"
		season_subtitle = "Blizzard • Rising Load"
		season_color = Color(0.98, 0.78, 0.36)
		hearth_shield = maxf(hearth_shield - 1.5 * delta_secs, 0.0)
		frost_focus = minf(frost_focus + 2.5 * regen_mult * delta_secs, 100.0)
	elif cpu_pct >= 25.0:
		season_name = "Zima"
		season_subtitle = "Deep Frost • Steady"
		season_color = Color(0.38, 0.86, 0.98)
		stability_streak_secs += int(delta_secs)
		var sh_regen := (1.2 + (2.0 if "iron_hearth" in equipped_talismans else 0.0))
		hearth_shield = minf(hearth_shield + sh_regen * delta_secs, max_sh)
		frost_focus = minf(frost_focus + 3.5 * regen_mult * delta_secs, 100.0)
	else:
		season_name = "Przedwiośnie"
		season_subtitle = "Thaw • Hearth Serene"
		season_color = Color(0.45, 0.94, 0.78)
		stability_streak_secs += int(delta_secs)
		var sh_regen := (2.2 + (2.0 if "iron_hearth" in equipped_talismans else 0.0))
		hearth_shield = minf(hearth_shield + sh_regen * delta_secs, max_sh)
		frost_focus = minf(frost_focus + 4.5 * regen_mult * delta_secs, 100.0)

	if hearth_shield <= 0.0:
		# Hearth Breach resets combo & triggers emergency ward recovery
		combo_count = 0
		combo_timer = 0.0
		hearth_shield = max_sh * 0.45
		_log("Hearth Ward breached by Blizzard! Emergency Shield restored (combo lost)")

	if "solstice_crown" in equipped_talismans:
		_crown_pulse_acc += delta_secs
		if _crown_pulse_acc >= 15.0:
			_crown_pulse_acc = 0.0
			damage_raid_boss(22.0, "Crown Auto-Pulse")

	if cpu_pct < 35.0:
		calm_trial_secs += int(delta_secs)
		if calm_trial_secs >= 20:
			_complete_trial("calm_vigil", "Trial Complete: Calm Vigil", 15, 35)
		if hunt_kind == 3:
			_advance_hunt(1)

	if stability_streak_secs > 0 and (stability_streak_secs % 15) == 0:
		_grant_rewards(2, 5, false)
		if (stability_streak_secs % 60) == 0:
			save_state()

func can_cast(ability_id: String, focus_cost: float) -> Dictionary:
	var cd := float(cooldowns.get(ability_id, 0.0))
	if cd > 0.0:
		return {"ok": false, "reason": "%s cooling (%.1fs)" % [ability_id, cd]}
	if ability_id == "solstice_nova" and solstice_charge >= 100.0:
		return {"ok": true, "reason": ""}
	if frost_focus < focus_cost:
		return {"ok": false, "reason": "Need %.0f Focus (have %.0f)" % [focus_cost, frost_focus]}
	return {"ok": true, "reason": ""}

func consume_ability(ability_id: String, focus_cost: float, base_cd: float) -> void:
	if ability_id == "solstice_nova" and solstice_charge >= 100.0:
		solstice_charge = 0.0
	else:
		frost_focus = maxf(frost_focus - focus_cost, 0.0)
	var cd_mult := 0.65 if ("swift_frost" in equipped_talismans) else 1.0
	cooldowns[ability_id] = base_cd * cd_mult

func damage_raid_boss(base_dmg: float, source_label: String) -> Dictionary:
	var dmg_mult := 1.4 if ("perun_core" in equipped_talismans) else 1.0
	var crit_chance := 0.25 if ("veles_fang" in equipped_talismans) else 0.08
	var is_crit := _rng.randf() < crit_chance
	var final_dmg := base_dmg * dmg_mult * (1.85 if is_crit else 1.0)
	boss_hp = maxf(boss_hp - final_dmg, 0.0)
	solstice_charge = minf(solstice_charge + 14.0, 100.0)

	var defeated := false
	var bonus_iskry := 0
	if boss_hp <= 0.0:
		defeated = true
		bosses_defeated += 1
		bonus_iskry = 28 + raid_wave * 8
		var defeated_name := get_raid_boss_name()
		raid_wave += 1
		_sync_boss_stats()
		_grant_rewards(bonus_iskry, bonus_iskry * 2, true)
		if bosses_defeated >= 3:
			_unlock_relic("raid_slayer")
		if hunt_kind == 2:
			_advance_hunt(1)
		pending_announcements.append({
			"kind": "rank",
			"title": "RAID BOSS VANQUISHED: " + defeated_name.to_upper(),
			"subtitle": "+%d Iskry • Entering Wave %d (%s)" % [bonus_iskry, raid_wave, get_raid_boss_name()],
		})
		_log("Vanquished %s in Wave %d (+%d Iskry)" % [defeated_name, raid_wave - 1, bonus_iskry])
		save_state()

	return {
		"damage": final_dmg,
		"crit": is_crit,
		"defeated": defeated,
		"bonus": bonus_iskry,
		"source": source_label,
	}

func _sync_boss_stats() -> void:
	boss_max_hp = 120.0 + float(raid_wave - 1) * 65.0
	boss_hp = boss_max_hp

func _bump_combo() -> void:
	combo_count += 1
	combo_timer = get_max_combo_time()
	if combo_count > best_combo:
		best_combo = combo_count
	if hunt_kind == 4 and combo_count >= 3:
		_advance_hunt(1)

func _record_bestiary_foe(proc_name: String, cpu_pct: float, mem_mib: float) -> void:
	if cpu_pct >= 30.0 or mem_mib >= 1500.0:
		bestiary["strzyga"] = int(bestiary.get("strzyga", 0)) + 1
	elif cpu_pct >= 10.0 or mem_mib >= 500.0:
		bestiary["bies"] = int(bestiary.get("bies", 0)) + 1
	elif cpu_pct >= 1.0 or mem_mib >= 120.0:
		bestiary["duch"] = int(bestiary.get("duch", 0)) + 1
	else:
		bestiary["iskierka"] = int(bestiary.get("iskierka", 0)) + 1

	if cpu_pct >= float(bestiary.get("top_foe_cpu", 0.0)):
		bestiary["top_foe"] = proc_name
		bestiary["top_foe_cpu"] = cpu_pct

func record_exorcism(proc_name: String, pid: int, cpu_pct: float, is_boss: bool = false, mem_mib: float = 0.0) -> int:
	exorcisms += 1
	_bump_combo()
	_record_bestiary_foe(proc_name, cpu_pct, mem_mib)
	var base := 16 + int(cpu_pct * 0.5) + (15 if is_boss else 0)
	var gained := _grant_rewards(base, base * 2, true)
	_unlock_relic("ash_ember")
	damage_raid_boss(80.0 + cpu_pct * 0.6, "Exorcise")
	if hunt_kind == 0:
		_advance_hunt(1)
	_log("Exorcised %s (PID %d) • x%.2f Combo (+%d Iskry)" % [proc_name, pid, get_combo_multiplier(), gained])
	save_state()
	return gained

func record_freeze(proc_name: String, pid: int, is_boss: bool = false, cpu_pct: float = 0.0, mem_mib: float = 0.0) -> int:
	freezes += 1
	_bump_combo()
	_record_bestiary_foe(proc_name, cpu_pct, mem_mib)
	var base := 9 + (10 if is_boss else 0)
	var gained := _grant_rewards(base, base * 2, true)
	_unlock_relic("frost_shackle")
	_complete_trial("freeze_bies", "Trial Complete: Ice Shackles", 12, 25)
	damage_raid_boss(48.0, "Frost Lance")
	if hunt_kind == 0:
		_advance_hunt(1)
	_log("Bound %s (PID %d) in Ice (+%d Iskry)" % [proc_name, pid, gained])
	save_state()
	return gained

func record_throttle(proc_name: String, pid: int) -> int:
	_bump_combo()
	var gained := _grant_rewards(6, 12, true)
	damage_raid_boss(34.0, "Perun's Bolt")
	if hunt_kind == 0:
		_advance_hunt(1)
	_log("Struck %s (PID %d) with Perun's Bolt (+%d Iskry)" % [proc_name, pid, gained])
	save_state()
	return gained

func record_thaw(proc_name: String, pid: int) -> void:
	_log("Thawed %s (PID %d) back to the Hearth" % [proc_name, pid])

func record_affinity_bind(proc_name: String, pid: int, mask: int) -> void:
	affinity_binds += 1
	_bump_combo()
	var gained := _grant_rewards(8, 16, true)
	_unlock_relic("rune_astrolabe")
	_complete_trial("rune_carver", "Trial Complete: Rune Carver", 15, 30)
	damage_raid_boss(36.0, "Rune Carve")
	_log("Carved core runes 0x%X onto %s (PID %d) (+%d Iskry)" % [mask, proc_name, pid, gained])
	save_state()

func record_ward_inscribed(pattern: String) -> void:
	wards_inscribed += 1
	_bump_combo()
	var gained := _grant_rewards(8, 16, true)
	_complete_trial("ward_scribe", "Trial Complete: Ward Scribe", 18, 40)
	damage_raid_boss(40.0, "Ward Seal")
	_log("Inscribed Automation Ward for '%s' (+%d Iskry)" % [pattern, gained])
	save_state()

func record_purge_cast(detail: String) -> void:
	purges_cast += 1
	_bump_combo()
	hearth_shield = minf(hearth_shield + 35.0, get_max_shield())
	_unlock_relic("purge_chalice")
	_complete_trial("purge_ram", "Trial Complete: Rite of Purging", 20, 45)
	damage_raid_boss(95.0, "Solstice Purge")
	if hunt_kind == 1:
		_advance_hunt(1)
	_log(detail)
	save_state()

func spend_sparks(cost: int) -> bool:
	if sparks < cost:
		return false
	sparks -= cost
	save_state()
	return true

func craft_or_toggle_talisman(talisman_id: String) -> Dictionary:
	var def: Dictionary = {}
	for t in TALISMAN_DEFS:
		if t["id"] == talisman_id:
			def = t
			break
	if def.is_empty():
		return {"ok": false, "message": "Unknown talisman"}

	if talisman_id in equipped_talismans:
		equipped_talismans.erase(talisman_id)
		save_state()
		return {"ok": true, "message": "Unequipped %s" % def["name"]}

	if talisman_id in crafted_talismans:
		if equipped_talismans.size() >= 3:
			return {"ok": false, "message": "All 3 Talisman slots full — unequip one first"}
		equipped_talismans.append(talisman_id)
		save_state()
		return {"ok": true, "message": "Equipped %s!" % def["name"]}

	var cost := int(def["cost"])
	if not spend_sparks(cost):
		return {"ok": false, "message": "Need %d Iskry to forge %s" % [cost, def["name"]]}
	crafted_talismans.append(talisman_id)
	if equipped_talismans.size() < 3:
		equipped_talismans.append(talisman_id)
	_log("Forged Talisman: %s (-%d Iskry)" % [def["name"], cost])
	save_state()
	return {"ok": true, "message": "Forged & equipped %s!" % def["name"]}

func select_or_unlock_aura(aura_id: String) -> Dictionary:
	if not AURAS.has(aura_id):
		return {"ok": false, "message": "Unknown aura"}
	if aura_id in unlocked_auras:
		active_aura = aura_id
		save_state()
		return {"ok": true, "message": "Attuned to %s" % AURAS[aura_id]["name"]}
	var cost: int = int(AURAS[aura_id]["cost"])
	if not spend_sparks(cost):
		return {"ok": false, "message": "Need %d Iskry to unlock %s" % [cost, AURAS[aura_id]["name"]]}
	unlocked_auras.append(aura_id)
	active_aura = aura_id
	_log("Unlocked Elemental Aura: %s (-%d Iskry)" % [AURAS[aura_id]["name"], cost])
	save_state()
	return {"ok": true, "message": "Unlocked & attuned: %s!" % AURAS[aura_id]["name"]}

func invoke_sanctum_blessing() -> Dictionary:
	var now := Time.get_ticks_msec()
	var elapsed := now - last_blessing_msec
	if elapsed < 10000:
		var wait_s := int(ceil(float(10000 - elapsed) / 1000.0))
		return {"ok": false, "message": "Altar cools for %ds before next Rite" % wait_s}
	last_blessing_msec = now
	blessings_used += 1
	_bump_combo()
	hearth_shield = minf(hearth_shield + 18.0, get_max_shield())
	frost_focus = minf(frost_focus + 20.0, 100.0)
	var gained := _grant_rewards(6, 12, true)
	damage_raid_boss(28.0, "Frost Blessing")
	_log("Invoked Marzanna's Frost Blessing (+%d Iskry, +18 Shield)" % gained)
	save_state()
	return {"ok": true, "message": "Frost Blessing granted (+%d Iskry, +18 Shield)" % gained}

func record_ward_event(text: String) -> void:
	_log(text)

func get_active_hunt_info() -> Dictionary:
	var titles := [
		{"title": "Hunt: Suppress Spirits", "desc": "Freeze, Throttle, or Exorcise spirits"},
		{"title": "Hunt: Purge the Wells", "desc": "Cast Rite of Purging (Trim RAM)"},
		{"title": "Hunt: Raid Vanguard", "desc": "Vanquish a Mythic Raid Boss"},
		{"title": "Hunt: Winter Vigil", "desc": "Hold system CPU < 35%% for %ds" % hunt_goal},
		{"title": "Hunt: Szał Zimy", "desc": "Reach a 3x Combo stack"},
	]
	var info: Dictionary = titles[hunt_kind % titles.size()]
	return {
		"title": info["title"],
		"desc": info["desc"],
		"cur": mini(hunt_progress, hunt_goal),
		"goal": hunt_goal,
	}

func _advance_hunt(amount: int) -> void:
	hunt_progress += amount
	if hunt_progress >= hunt_goal:
		hunts_completed += 1
		var reward := 18 + hunts_completed * 3
		_grant_rewards(reward, reward * 2, false)
		pending_announcements.append({
			"kind": "trial",
			"title": "WINTER HUNT COMPLETE!",
			"subtitle": "+%d Iskry • Next Hunt Rolled" % reward,
		})
		hunt_kind = (hunt_kind + 1) % 5
		hunt_progress = 0
		hunt_goal = [2, 1, 1, 18, 1][hunt_kind]
		save_state()

func get_trials_status() -> Array[Dictionary]:
	return [
		{
			"id": "calm_vigil",
			"title": "Calm Vigil",
			"desc": "Hold system CPU below 35% for 20s (+15 Iskry)",
			"cur": mini(calm_trial_secs, 20),
			"goal": 20,
			"done": "calm_vigil" in completed_trials,
		},
		{
			"id": "freeze_bies",
			"title": "Ice Shackles",
			"desc": "Freeze any process (Bies) (+12 Iskry)",
			"cur": mini(freezes, 1),
			"goal": 1,
			"done": "freeze_bies" in completed_trials,
		},
		{
			"id": "rune_carver",
			"title": "Rune Carver",
			"desc": "Bind CPU Core Affinity onto a process (+15 Iskry)",
			"cur": mini(affinity_binds, 1),
			"goal": 1,
			"done": "rune_carver" in completed_trials,
		},
		{
			"id": "ward_scribe",
			"title": "Ward Scribe",
			"desc": "Inscribe an Automation Ward rule (+18 Iskry)",
			"cur": mini(wards_inscribed, 1),
			"goal": 1,
			"done": "ward_scribe" in completed_trials,
		},
		{
			"id": "purge_ram",
			"title": "Rite of Purging",
			"desc": "Cast Working-Set RAM Purge (+20 Iskry)",
			"cur": mini(purges_cast, 1),
			"goal": 1,
			"done": "purge_ram" in completed_trials,
		},
	]

func get_rank_title() -> String:
	return str(get_rank_progress().get("title", "Stróż Iskry"))

func get_rank_progress() -> Dictionary:
	if renown >= 1500:
		return {"title": "Władca Przesilenia", "next": "Apex", "progress": 1.0, "req": 1500}
	if renown >= 700:
		return {"title": "Arcykapłan Śnieżycy", "next": "Władca Przesilenia", "progress": float(renown - 700) / 800.0, "req": 1500}
	if renown >= 300:
		return {"title": "Pogromca Zamieci", "next": "Arcykapłan Śnieżycy", "progress": float(renown - 300) / 400.0, "req": 700}
	if renown >= 100:
		return {"title": "Zaklinacz Mrozu", "next": "Pogromca Zamieci", "progress": float(renown - 100) / 200.0, "req": 300}
	return {"title": "Stróż Iskry", "next": "Zaklinacz Mrozu", "progress": float(renown) / 100.0, "req": 100}

static func classify_spirit(cpu_pct: float, mem_mib: float) -> String:
	if cpu_pct >= 30.0 or mem_mib >= 1500.0:
		return "Strzyga (Apex Hog)"
	if cpu_pct >= 10.0 or mem_mib >= 500.0:
		return "Bies (Heavy)"
	if cpu_pct >= 1.0 or mem_mib >= 120.0:
		return "Duch (Active)"
	return "Iskierka (Idle)"

func _grant_rewards(base_sparks: int, base_renown: int, apply_combo: bool) -> int:
	var mult := get_combo_multiplier() if apply_combo else 1.0
	if apply_combo and ("veles_fang" in equipped_talismans):
		mult *= 1.4
	var final_sparks := maxi(int(round(float(base_sparks) * mult)), 1)
	var final_renown := maxi(int(round(float(base_renown) * mult)), 1)
	sparks += final_sparks
	renown += final_renown
	if renown >= 300:
		_unlock_relic("solstice_crown")
	var new_rank := get_rank_title()
	if not _last_rank_title.is_empty() and new_rank != _last_rank_title:
		_last_rank_title = new_rank
		pending_announcements.append({
			"kind": "rank",
			"title": "ASCENDED TO " + new_rank.to_upper(),
			"subtitle": "Sława %d • Hearthkeeper Mastery Increased" % renown,
		})
	return final_sparks

func _complete_trial(id: String, title: String, reward_sparks: int, reward_renown: int) -> void:
	if id in completed_trials:
		return
	completed_trials.append(id)
	_grant_rewards(reward_sparks, reward_renown, false)
	pending_announcements.append({
		"kind": "trial",
		"title": title,
		"subtitle": "+%d Iskry  |  +%d Sława" % [reward_sparks, reward_renown],
	})
	_log("%s (+%d Iskry)" % [title, reward_sparks])
	save_state()

func _unlock_relic(id: String) -> void:
	if id in unlocked_relics:
		return
	unlocked_relics.append(id)
	for r in RELIC_DEFS:
		if r["id"] == id:
			pending_announcements.append({
				"kind": "relic",
				"title": "RELIC UNLOCKED: " + str(r["name"]),
				"subtitle": str(r["desc"]),
			})
			_log("Relic Unlocked: %s" % str(r["name"]))
			break

func save_state() -> void:
	var data := {
		"sparks": sparks,
		"renown": renown,
		"exorcisms": exorcisms,
		"freezes": freezes,
		"affinity_binds": affinity_binds,
		"wards_inscribed": wards_inscribed,
		"purges_cast": purges_cast,
		"blessings_used": blessings_used,
		"raid_wave": raid_wave,
		"bosses_defeated": bosses_defeated,
		"best_combo": best_combo,
		"hunts_completed": hunts_completed,
		"hunt_kind": hunt_kind,
		"hunt_progress": hunt_progress,
		"hunt_goal": hunt_goal,
		"active_aura": active_aura,
		"unlocked_auras": unlocked_auras,
		"crafted_talismans": crafted_talismans,
		"equipped_talismans": equipped_talismans,
		"unlocked_relics": unlocked_relics,
		"completed_trials": completed_trials,
		"bestiary": bestiary,
	}
	var f := FileAccess.open(SAVE_PATH, FileAccess.WRITE)
	if f:
		f.store_string(JSON.stringify(data))

func load_state() -> void:
	if not FileAccess.file_exists(SAVE_PATH):
		return
	var f := FileAccess.open(SAVE_PATH, FileAccess.READ)
	if not f:
		return
	var parsed = JSON.parse_string(f.get_as_text())
	if typeof(parsed) == TYPE_DICTIONARY:
		sparks = maxi(int(parsed.get("sparks", 40)), 0)
		renown = int(parsed.get("renown", 0))
		exorcisms = int(parsed.get("exorcisms", 0))
		freezes = int(parsed.get("freezes", 0))
		affinity_binds = int(parsed.get("affinity_binds", 0))
		wards_inscribed = int(parsed.get("wards_inscribed", 0))
		purges_cast = int(parsed.get("purges_cast", 0))
		blessings_used = int(parsed.get("blessings_used", 0))
		raid_wave = maxi(int(parsed.get("raid_wave", 1)), 1)
		bosses_defeated = int(parsed.get("bosses_defeated", 0))
		best_combo = maxi(int(parsed.get("best_combo", 1)), 1)
		hunts_completed = int(parsed.get("hunts_completed", 0))
		hunt_kind = int(parsed.get("hunt_kind", 0))
		hunt_progress = int(parsed.get("hunt_progress", 0))
		hunt_goal = maxi(int(parsed.get("hunt_goal", 2)), 1)
		active_aura = str(parsed.get("active_aura", "frost"))
		unlocked_auras.clear()
		for a in parsed.get("unlocked_auras", ["frost"]):
			unlocked_auras.append(str(a))
		crafted_talismans.clear()
		for c in parsed.get("crafted_talismans", []):
			crafted_talismans.append(str(c))
		equipped_talismans.clear()
		for eq in parsed.get("equipped_talismans", []):
			equipped_talismans.append(str(eq))
		unlocked_relics.clear()
		for r in parsed.get("unlocked_relics", []):
			unlocked_relics.append(str(r))
		completed_trials.clear()
		for t in parsed.get("completed_trials", []):
			completed_trials.append(str(t))
		var b = parsed.get("bestiary", {})
		if typeof(b) == TYPE_DICTIONARY:
			bestiary = b

func _log(entry: String) -> void:
	chronicle.push_front(entry)
	if chronicle.size() > 16:
		chronicle.resize(16)
