// WarrWallpaper example shader: warrwallpaper_redshift.hlsl
// A crimson energy lattice that bends toward the cursor and sends out a
// pulsing shockwave while the left mouse button is held.
// Contract: M7Uniforms cbuffer, fs_main entry (see assets/shaders/uniforms.wgsl).

cbuffer M7Uniforms : register(b0) {
    float4 viewport; // xy = pixels, z = seconds, w = aspect
    float4 tint;
    float4 audio;    // normalized bass / low-mid / high-mid / overall
    float4 geometry; // canvas scale for Fill/Fit/Stretch
    float4 mouse;    // xy = pointer uv, z = left button, w = pointer here
};

float hash21(float2 p) {
    return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453);
}

float4 fs_main(float2 uv : TEXCOORD0) : SV_Target {
    float t = viewport.z;
    float aspect = max(viewport.w, 0.001);
    float2 p = (uv - 0.5) * geometry.xy + 0.5;
    if (any(p < 0.0) || any(p > 1.0)) {
        return float4(0.0, 0.0, 0.0, 1.0);
    }

    float2 mp = (mouse.xy - 0.5) * geometry.xy + 0.5;
    float onDisplay = mouse.w;
    float pressed = mouse.z * onDisplay;
    float2 q = (p - 0.5) * float2(aspect, 1.0);
    float2 cursor = (mp - 0.5) * float2(aspect, 1.0);
    float2 delta = q - cursor;
    float distanceToCursor = length(delta);
    float cursorField = onDisplay * exp(-distanceToCursor * distanceToCursor * 12.0);

    // The cursor pulls the grid inward; audio adds a subtle pulse to the core.
    float2 warped = q - normalize(delta + 1e-5) * cursorField * 0.045;
    float2 gridUv = warped * float2(13.0, 9.0);
    float2 lineDist = abs(frac(gridUv) - 0.5);
    float grid = 1.0 - smoothstep(0.025, 0.075, min(lineDist.x, lineDist.y));
    float gridPulse = 0.65 + 0.25 * sin(t * 1.4 + length(warped) * 8.0) + audio.x * 0.45;

    float2 cell = floor(warped * 7.0);
    float seed = hash21(cell);
    float2 local = frac(warped * 7.0) - 0.5;
    float2 drift = 0.16 * float2(sin(t * (0.7 + seed) + seed * 18.0),
                                  cos(t * (0.5 + seed) + seed * 25.0));
    float ember = exp(-dot(local - drift, local - drift) * 95.0)
                * smoothstep(0.72, 0.98, seed);

    float ringPhase = frac(t * 0.55);
    float shockwave = pressed
                    * exp(-abs(distanceToCursor - ringPhase * 0.62) * 75.0)
                    * (1.0 - ringPhase);
    float cursorCore = onDisplay * exp(-distanceToCursor * distanceToCursor * 75.0);
    float3 col = float3(0.008, 0.004, 0.008);
    col += float3(0.55, 0.018, 0.045) * grid * gridPulse;
    col += float3(1.0, 0.075, 0.025) * ember * (0.45 + audio.z * 0.5);
    col += float3(1.0, 0.025, 0.055) * cursorField * 0.55;
    col += float3(1.0, 0.26, 0.08) * cursorCore * (0.35 + pressed * 0.8 + audio.x * 0.4);
    col += float3(1.0, 0.055, 0.025) * shockwave * 1.4;

    float vignette = saturate(1.0 - dot(q, q) * 0.75);
    float dither = (hash21(floor(uv * viewport.xy)) - 0.5) * (1.0 / 255.0);
    return float4(saturate(col * vignette + dither) * tint.rgb, 1.0);
}
