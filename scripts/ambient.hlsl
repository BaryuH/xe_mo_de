// Windows Terminal supplies premultiplied text and the ambient-wallpaper RGB PNG.
Texture2D terminal : register(t0);
Texture2D film : register(t1);
SamplerState linearSampler : register(s0);
cbuffer PixelShaderSettings : register(b0) {
    float Time;
    float Scale;
    float2 Resolution;
    float4 Background;
};

// 256 frames * 6 scanlines followed by 6 rows of 130 glyphs (12x24).
static const float2 texel = 1.0 / float2(1560.0, 1680.0);
static const float2 glyphSize = float2(12.0, 24.0);

float3 readFrame(float frame, float2 address, float2 glyphPixel) {
    // Every group of 16 frames stores each five-row slice together, in time order.
    float group = floor(frame / 16.0);
    float y = group * 96.0 + address.y * 16.0 + (frame - group * 16.0);
    float2 p = float2(address.x, y) + 0.5;
    // Sample data only at texel centers. WIC's opaque BGRA_UNORM view returns RGB.
    float3 bg = film.SampleLevel(linearSampler, p * texel, 0).rgb;
    float3 fg = film.SampleLevel(linearSampler, (p + float2(520, 0)) * texel, 0).rgb;
    float2 tile = round(film.SampleLevel(linearSampler, (p + float2(1040, 0)) * texel, 0).rg * 255.0);
    float2 mask = float2(0, 1536) + tile * glyphSize + glyphPixel;
    float coverage = film.SampleLevel(linearSampler, mask * texel, 0).r;
    return lerp(bg, fg, coverage);
}

float4 main(float4 pos : SV_POSITION, float2 uv : TEXCOORD) : SV_TARGET {
    float4 text = terminal.Sample(linearSampler, uv);
    if (text.a >= 1.0) return text;

    // Center-cover at square world scale (two units per row). On extreme splits,
    // feather into the real backdrop rather than cropping away the whole subject.
    float2 fit = Resolution / float2(104.0, 60.0);
    float zoom = min(max(fit.x, fit.y), 1.33 * min(fit.x, fit.y));
    float2 offset = (uv - 0.5) * fit / zoom;
    float edge = 0.5 - max(abs(offset.x), abs(offset.y));
    if (edge <= 0.0) return text;
    float2 cell = (offset + 0.5) * float2(104.0, 30.0);
    float slice = floor(cell.y / 5.0);
    float2 address = float2(floor(cell.x) + 104.0 * (floor(cell.y) - slice * 5.0), slice);
    // Only mask coverage may interpolate; clamp to the outermost pixel centers.
    float2 glyphPixel = clamp(frac(cell) * glyphSize, 0.5, glyphSize - 0.5);

    // Terminal's clock wraps at 1000 s. The ten-second period divides it exactly.
    // Both clips move during the dissolve: frame 15 flows directly into frame 16.
    float tick = floor(frac(Time * 0.1) * 240.0);
    float3 art = readFrame(tick + 16.0, address, glyphPixel);
    [branch] if (tick >= 224.0) {
        float3 head = readFrame(tick - 224.0, address, glyphPixel);
        art = lerp(art, head, smoothstep(224.0, 239.0, tick));
    }

    // Terminal composites the window tint separately: an empty cell has zero
    // coverage in t0. Composite premultiplied artwork behind the text layer.
    float light = 0.55 + 0.45 * smoothstep(0.06, 0.58, uv.y + 0.42 * uv.x);
    float peak = max(art.r, max(art.g, art.b));
    float gain = 0.44 * light * smoothstep(0.0, 0.036, edge);
    return text + float4(art, peak) * (gain * (1.0 - text.a));
}
