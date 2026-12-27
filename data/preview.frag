#version 440
// The same picture as picture.fx, for the example in the window. tests/ checks that both stay alike. Build: qsb --glsl "100es,120,150" --hlsl 50 --msl 12 -o preview.frag.qsb preview.frag
layout(location = 0) in vec2 qt_TexCoord0;
layout(location = 0) out vec4 fragColor;
layout(std140, binding = 0) uniform buf { mat4 qt_Matrix; float qt_Opacity; float crisp; float clarity; float vivid; float curved; float split; float zoom; vec2 area; };
layout(binding = 1) uniform sampler2D source;
float inside() { vec2 p = abs(qt_TexCoord0 * area - area * 0.5) - area * 0.5 + 20.0; return clamp(20.5 - length(max(p, 0.0)), 0.0, 1.0) * qt_Opacity; }
vec3 at(vec2 d) { return texture(source, qt_TexCoord0 + d / area).rgb; }
float luma(vec3 c) { return dot(c, vec3(0.299, 0.587, 0.114)); }
void main() {
    vec3 c = at(vec2(0.0));
    if (qt_TexCoord0.x < split) { fragColor = vec4(c, 1.0) * inside(); return; }
    float l = luma(c), z = zoom;
    vec3 n = at(vec2(0, -z)), s = at(vec2(0, z)), w = at(vec2(-z, 0)), e = at(vec2(z, 0));
    vec3 lo = min(c, min(min(n, s), min(w, e))), hi = max(c, max(max(n, s), max(w, e)));
    float room = clamp(min(luma(lo), 1.0 - luma(hi)) / max(luma(hi), 0.001), 0.0, 1.0);
    vec3 fine = c + (c - (n + s + w + e) * 0.25) * crisp * (0.35 + 1.4 * sqrt(room));
    vec3 slack = (hi - lo) * 0.18;
    fine = clamp(fine, lo - slack, hi + slack);
    float wide = 0.0;
    for (int i = 0; i < 4; i++) {
        float a = float(i) * 1.5707963 + 0.39;
        float b = a + 0.7853982; vec2 d = vec2(cos(a), sin(a)), o = vec2(cos(b), sin(b));
        wide += luma(at(d * 5.0 * z)) * 0.6 + luma(at(o * 13.0 * z)) * 0.4;
    }
    wide /= 4.0;
    float middle = 1.0 - pow(abs(l * 2.0 - 1.0), 2.0);
    fine += clamp(l - wide, -0.16, 0.16) * clarity * middle;
    vec3 curve = fine * fine * (3.0 - 2.0 * fine);
    fine = mix(fine, curve, curved);
    float top = max(fine.r, max(fine.g, fine.b)), low = min(fine.r, min(fine.g, fine.b));
    float strong = clamp((top - low) / max(top, 0.001), 0.0, 1.0);
    fine = mix(vec3(luma(fine)), fine, 1.0 + vivid * (1.0 - strong * 0.75));
    fragColor = vec4(clamp(fine, 0.0, 1.0), 1.0) * inside();
}
