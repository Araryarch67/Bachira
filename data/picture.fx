// Bachira's picture: finer lines, clearer shapes, richer color. It runs in gamescope, on the finished picture, so nothing of it is in the game.
// Bachira fills in the numbers between @ and @.
uniform float Zoom = @zoom@;
uniform float Sharp = @sharp@;
uniform float Clarity = @clarity@;
uniform float Vivid = @color@;
uniform float Curved = @depth@;

texture2D Picture : COLOR;
sampler2D Screen { Texture = Picture; AddressU = CLAMP; AddressV = CLAMP; };

void Corner(in uint id : SV_VertexID, out float4 pos : SV_Position, out float2 uv : TEXCOORD0) {
    uv = float2(id == 2 ? 2.0 : 0.0, id == 1 ? 2.0 : 0.0);
    pos = float4(uv * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
}
float3 at(float2 uv, float2 d) { return tex2Dlod(Screen, float4(uv + d * float2(1.0 / BUFFER_WIDTH, 1.0 / BUFFER_HEIGHT), 0.0, 0.0)).rgb; }
float luma(float3 c) { return dot(c, float3(0.299, 0.587, 0.114)); }

float4 Better(float4 pos : SV_Position, float2 uv : TEXCOORD0) : SV_Target {
    float3 c = at(uv, float2(0.0, 0.0));
    float l = luma(c);

    // finer lines, less where there is much contrast already, and never beyond what is around: no white seams
    float z = Zoom;
    float3 n = at(uv, float2(0, -z)), s = at(uv, float2(0, z)), w = at(uv, float2(-z, 0)), e = at(uv, float2(z, 0));
    float3 lo = min(c, min(min(n, s), min(w, e))), hi = max(c, max(max(n, s), max(w, e)));
    float room = saturate(min(luma(lo), 1.0 - luma(hi)) / max(luma(hi), 0.001));
    float3 fine = c + (c - (n + s + w + e) * 0.25) * Sharp * (0.35 + 1.4 * sqrt(room));
    float3 slack = (hi - lo) * 0.18;
    fine = clamp(fine, lo - slack, hi + slack);

    // clearer shapes: what is lighter than its surroundings gets a little lighter, and the other way round
    float wide = 0.0;
    for (int i = 0; i < 4; i++) {
        float a = i * 1.5707963 + 0.39;
        float2 d, o; sincos(a, d.y, d.x); sincos(a + 0.7853982, o.y, o.x);
        wide += luma(at(uv, d * 5.0 * z)) * 0.6 + luma(at(uv, o * 13.0 * z)) * 0.4;
    }
    wide /= 4.0;
    float middle = 1.0 - pow(abs(l * 2.0 - 1.0), 2.0);
    fine += clamp(l - wide, -0.16, 0.16) * Clarity * middle;

    // depth: a soft curve, dark stays dark and light stays light
    float3 curve = fine * fine * (3.0 - 2.0 * fine);
    fine = lerp(fine, curve, Curved);

    // color: pale ones gain more than strong ones, and gray stays gray
    float top = max(fine.r, max(fine.g, fine.b)), low = min(fine.r, min(fine.g, fine.b));
    float strong = saturate((top - low) / max(top, 0.001));
    fine = lerp(luma(fine).xxx, fine, 1.0 + Vivid * (1.0 - strong * 0.75));

    // half a step of noise against bands in the sky
    float grain = frac(52.9829189 * frac(dot(pos.xy, float2(0.06711056, 0.00583715)))) - 0.5;
    return float4(saturate(fine + grain / 255.0), 1.0);
}
technique Bachira { pass { VertexShader = Corner; PixelShader = Better; } }
