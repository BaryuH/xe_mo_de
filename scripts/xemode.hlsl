// Windows Terminal supplies premultiplied text and the xemode-wallpaper RGB PNG.
Texture2D terminal : register(t0);
Texture2D film : register(t1);
SamplerState linearSampler : register(s0);
cbuffer PixelShaderSettings : register(b0) {
    float Time;
    float Scale;
    float2 Resolution;
    float4 Background;
};

// Each of 256 instants uses one scanline per five text rows. The last
// six glyph rows are independent of the scene resolution.
static const float2 glyphSize = float2(12.0, 24.0);

struct CellAddress {
    uint2 data;
    uint groupStride;
    uint plane;
    float2 glyph;
    float2 texel;
};

float3 readFrame(uint frame, CellAddress cell) {
    // Never filter tile IDs or mix data across planes / 16-frame group edges.
    uint2 p = cell.data;
    p.y += (frame >> 4) * cell.groupStride + (frame & 15u);
    float3 bg = film.Load(int3(p, 0)).rgb;
    float3 tile = film.Load(int3(p.x + 2 * cell.plane, p.y, 0)).rgb;
    // Blue: 255 = solid, 128 = top half, 0 = mask (also all older atlases).
    [branch] if (tile.b <= 0.75) {
        float3 fg = film.Load(int3(p.x + cell.plane, p.y, 0)).rgb;
        float coverage = saturate(12.5 - cell.glyph.y);
        [branch] if (tile.b == 0.0) {
            float2 mask = cell.glyph + round(tile.rg * 255.0) * glyphSize;
            mask.y += cell.groupStride * 16u;
            coverage = film.SampleLevel(linearSampler, mask * cell.texel, 0).r;
        }
        bg = lerp(bg, fg, coverage);
    }
    return bg;
}

float3 playback(uint frame, float phase, CellAddress cell) {
    float3 a = readFrame(frame, cell);
    // Uniform for the entire draw: Eco shows the baked 24 Hz stream directly,
    // so no second frame's color planes or glyph are fetched between ticks.
    [branch] if (cell.plane != 90u * 5u) {
        a = lerp(a, readFrame(frame + 1, cell), phase);
    }
    return a;
}

float4 main(float4 pos : SV_POSITION, float2 uv : TEXCOORD) : SV_TARGET {
    float4 text = terminal.Sample(linearSampler, uv);
    [branch] if (text.a >= 1.0) return text;

    // Center-cover at square world scale (two units per row). On extreme splits,
    // feather into the real backdrop rather than cropping away the whole subject.
    uint width, height;
    film.GetDimensions(width, height);
    uint cols = width / 15u;
    uint dataHeight = height - 144u;
    uint slices = dataHeight / 256u;
    float2 fit = Resolution / float2(cols, slices * 10);
    float zoom = min(max(fit.x, fit.y), 1.33 * min(fit.x, fit.y));
    float2 offset = (uv - 0.5) * fit / zoom;
    float edge = 0.5 - max(abs(offset.x), abs(offset.y));
    if (edge <= 0.0) return text;
    float2 cell = (offset + 0.5) * float2(cols, slices * 5);
    uint row = uint(cell.y);
    CellAddress address;
    address.data = uint2(uint(cell.x) + cols * (row % 5u), (row / 5u) * 16u);
    address.groupStride = slices * 16;
    address.plane = cols * 5;
    address.glyph = clamp(frac(cell) * glyphSize, 0.5, glyphSize - 0.5);
    address.texel = 1.0 / float2(width, height);

    // Resolve each glyph before interpolation. At the loop seam the last
    // interval is entirely frames 15 -> 16, never a read past frame 255.
    float clock = frac(Time * 0.1) * 240.0;
    uint tick = uint(clock);
    float phase = frac(clock);
    float3 art;
    [branch] if (tick >= 239) {
        art = playback(15, phase, address);
    } else {
        art = playback(tick + 16, phase, address);
        [branch] if (tick >= 224) {
            float3 head = playback(tick - 224, phase, address);
            art = lerp(art, head, smoothstep(224.0, 239.0, clock));
        }
    }

    // Terminal composites the window tint separately: an empty cell has zero
    // coverage in t0. Composite premultiplied artwork behind the text layer.
    float light = 0.55 + 0.45 * smoothstep(0.06, 0.58, uv.y + 0.42 * uv.x);
    float peak = max(art.r, max(art.g, art.b));
    float gain = 0.44 * light * smoothstep(0.0, 0.036, edge);
    return text + float4(art, peak) * (gain * (1.0 - text.a));
}
