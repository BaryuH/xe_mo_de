// Windows Terminal composites this premultiplied layer above acrylic, behind the actual text.
Texture2D terminal : register(t0);
Texture2D atlas : register(t1);
SamplerState linearSampler : register(s0);
cbuffer PixelShaderSettings : register(b0) {
    float Time;
    float Scale;
    float2 Resolution;
    float4 Background;
};

// The atlas has six independently moving seamless strips; see reef.py.
float3 band(float x, float y, float offset, float height) {
    float3 color = 0;
    [branch] if (y >= 0 && y < height) {
        float2 uv = float2(frac(x / 1008.0), (offset + clamp(y, .5, height - .5)) / 1120.0);
        color = atlas.SampleLevel(linearSampler, uv, 0).rgb;
    }
    return color;
}

float3 school(float2 p, float speed, float y, float offset, float height, float phase) {
    // No swimmer can reach beyond the strip plus refraction and tail motion.
    float3 color = 0;
    [branch] if (abs(p.y - y) <= height * .54 + 25.) {
        float x = p.x - speed * Time;
        // The centre line leads. Outer swimmers follow a delayed wave, fins beating faster.
        float wave = p.x * .007 + phase + Time * .49;
        float depth = p.y - y - 15.0 * sin(wave) - 6.0 * cos(.013 * p.x - Time * .39 + phase);
        float swing = sin(Time * 3.5 + x * .046 + phase);
        depth = depth * (1 + .057 * cos(wave)) + swing * 1.95;
        x += 7.0 * sin(.024 * p.y + phase + Time * .9) + 1.4 * swing;
        color = band(x, depth + height * .5, offset, height);
    }
    return color;
}

float4 main(float4 pos : SV_POSITION, float2 uv : TEXCOORD) : SV_TARGET {
    float4 text = terminal.Sample(linearSampler, uv);
    [branch] if (text.a >= 1.0) return text;
    // Use the height for both axes to keep character cells square in any pane.
    float2 p = float2((uv.x - .5) * 560.0 * Resolution.x / Resolution.y + 504.0, uv.y * 560.0);
    float t = Time;
    float surface = 1 - uv.y;
    float shaft = .032 * (p.x - p.y * .31) + .65 * sin(.018 * p.x + t * .39);
    float rays = .5 + .31 * sin(shaft + .4 * t) + .19 * sin(shaft * .42 - .27 * t);
    float3 scene = float3(.002, .095, .135) * surface * surface * (.45 + rays);
    scene += .26 * band(p.x + 14.0 * sin(t*.51 + .017*p.x), p.y + 2*sin(shaft), 1056, 64);
    scene += .29 * school(p, -32, 147, 0, 160, 1.7);
    scene += .49 * school(p, 59, 268, 160, 240, .2);
    scene += .50 * school(p, -77, 403, 400, 184, 4.4);
    float sway = (560 - p.y) * .053 * sin(t * 1.25 + p.x * .023 + p.y * .021);
    scene += .47 * band(p.x + sway, p.y - 368, 584, 192);
    float bubbleY = p.y + t * 24 + 8 * cos(p.x * .003 + t * .38);
    float bubbleX = p.x + 6 * cos(p.y * .038 + t * .94) + 8 * sin(t * .51);
    scene += (.19 + .11 * rays) * band(bubbleX, frac(bubbleY / 280) * 280, 776, 280);
    // Keep the prompt corner quiet and protect opaque cells including TUI backgrounds.
    scene *= .52 + .48 * smoothstep(.08, .59, uv.y + uv.x * .4);
    float a = max(scene.r, max(scene.g, scene.b));
    return text + float4(scene, a) * (1 - text.a) * min(1.0, .54 / max(a, .001));
}
