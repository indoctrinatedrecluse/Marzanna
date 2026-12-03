shader_type canvas_item;

uniform vec4 aura_color : source_color = vec4(0.36, 0.88, 1.0, 1.0);
uniform float heat_ratio : hint_range(0.0, 1.0) = 0.2;
uniform float bless_flash : hint_range(0.0, 1.0) = 0.0;

void fragment() {
	vec4 tex = texture(TEXTURE, UV);
	vec2 c = UV - vec2(0.5);
	float dist = length(c);

	// Soft circular/oval vignette mask so portrait melts cleanly into the astrolabe shrine
	float mask = 1.0 - smoothstep(0.38, 0.52, dist);
	float rim = smoothstep(0.30, 0.44, dist) * (1.0 - smoothstep(0.44, 0.52, dist));

	float pulse = 0.75 + 0.25 * sin(TIME * (2.0 + heat_ratio * 4.0));
	vec3 col = tex.rgb;
	col += aura_color.rgb * rim * (0.65 + heat_ratio * 0.85) * pulse;
	col += vec3(0.65, 0.96, 1.0) * bless_flash * 0.85;

	COLOR = vec4(col, tex.a * mask);
}
