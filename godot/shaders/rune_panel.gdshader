shader_type canvas_item;

uniform vec4 panel_fill : source_color = vec4(0.055, 0.082, 0.125, 0.90);
uniform vec4 rim_color : source_color = vec4(0.28, 0.78, 0.95, 0.55);
uniform float pulse_speed : hint_range(0.0, 5.0) = 1.2;
uniform float active_glow : hint_range(0.0, 1.0) = 0.35;

void fragment() {
	vec2 uv = UV;
	float border_x = min(uv.x, 1.0 - uv.x);
	float border_y = min(uv.y, 1.0 - uv.y);
	float border = smoothstep(0.028, 0.0, min(border_x, border_y));

	float shimmer = 0.65 + 0.35 * sin(TIME * pulse_speed + uv.x * 6.2831);
	vec4 col = panel_fill;
	col.rgb = mix(col.rgb, rim_color.rgb, border * (0.45 + active_glow * 0.55) * shimmer);
	col.a = mix(panel_fill.a, 0.98, border);
	COLOR = col;
}
