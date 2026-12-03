shader_type canvas_item;

uniform vec4 obsidian_color : source_color = vec4(0.020, 0.030, 0.052, 1.0);
uniform vec4 aurora_color : source_color = vec4(0.08, 0.26, 0.40, 1.0);
uniform vec4 frost_color : source_color = vec4(0.36, 0.88, 1.0, 1.0);
uniform vec4 ember_color : source_color = vec4(0.98, 0.34, 0.16, 1.0);
uniform float frost_intensity : hint_range(0.0, 1.0) = 0.42;
uniform float heat_ratio : hint_range(0.0, 1.0) = 0.18;

float hash(vec2 p) {
	return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}

float noise(vec2 p) {
	vec2 i = floor(p);
	vec2 f = fract(p);
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(
		mix(hash(i + vec2(0.0, 0.0)), hash(i + vec2(1.0, 0.0)), u.x),
		mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
		u.y
	);
}

float fbm(vec2 p) {
	float v = 0.0;
	float a = 0.5;
	for (int i = 0; i < 4; i++) {
		v += a * noise(p);
		p *= 2.03;
		a *= 0.5;
	}
	return v;
}

void fragment() {
	vec2 uv = UV;
	vec2 centered = uv - vec2(0.5);
	float dist = length(centered * vec2(1.18, 1.0));

	// Creeping frost crystal veins along screen edges
	float edge = smoothstep(0.22, 0.86, dist);
	float ice_fbm = fbm(uv * 7.5 + vec2(TIME * 0.025, -TIME * 0.035));
	float crystal = abs(fbm(uv * 22.0 - vec2(TIME * 0.05, TIME * 0.02)) - 0.5) * 2.0;
	float vein = pow(1.0 - clamp(crystal, 0.0, 1.0), 3.0);
	float frost_mask = smoothstep(0.26, 0.88, ice_fbm * edge + vein * 0.45 * edge);

	// Dual Slavic northern aurora ribbons
	float aurora_wave1 = sin(uv.x * 5.2 + TIME * 0.28 + ice_fbm * 3.2) * 0.5 + 0.5;
	float aurora_band1 = smoothstep(0.45, 0.0, abs(uv.y - 0.16 - aurora_wave1 * 0.14)) * 0.34;
	float aurora_wave2 = cos(uv.x * 3.8 - TIME * 0.22 + ice_fbm * 2.5) * 0.5 + 0.5;
	float aurora_band2 = smoothstep(0.50, 0.0, abs(uv.y - 0.84 + aurora_wave2 * 0.10)) * 0.20;

	vec3 base = mix(obsidian_color.rgb, aurora_color.rgb, aurora_band1 + aurora_band2);
	vec3 rim_glow = mix(frost_color.rgb, ember_color.rgb, smoothstep(0.55, 0.95, heat_ratio));

	// Crackle ember shock pulse during Gniew Marzanny
	float wrath_pulse = (0.5 + 0.5 * sin(TIME * 5.5)) * smoothstep(0.68, 1.0, heat_ratio);
	float wrath_vignette = pow(edge, 2.2) * wrath_pulse * 0.55;
	vec3 col = mix(base, rim_glow, frost_mask * (frost_intensity + wrath_pulse * 0.35));
	col += ember_color.rgb * wrath_vignette;

	COLOR = vec4(col, 1.0);
}
