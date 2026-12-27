#version 300 es
// Bachira: sharper lines. A pixel moves away from its neighbors, but never beyond the lightest and darkest of them, so there are no halos
precision highp float;
in vec2 v_texcoord;
uniform sampler2D tex;
layout(location = 0) out vec4 fragColor;
void main() {
    vec4 c = texture(tex, v_texcoord);
    vec2 p = 1.0 / vec2(textureSize(tex, 0));
    vec3 a = texture(tex, v_texcoord + vec2(p.x, 0.0)).rgb, b = texture(tex, v_texcoord - vec2(p.x, 0.0)).rgb;
    vec3 d = texture(tex, v_texcoord + vec2(0.0, p.y)).rgb, e = texture(tex, v_texcoord - vec2(0.0, p.y)).rgb;
    vec3 low = min(c.rgb, min(min(a, b), min(d, e))), high = max(c.rgb, max(max(a, b), max(d, e)));
    fragColor = vec4(clamp(c.rgb + (4.0 * c.rgb - a - b - d - e) * @much@, low, high), c.a);
}
