// The Town in 3D: every thing is one of three shapes (a block with round corners, a ball, a flat square), drawn many times.
// x and y lie on the ground, z goes up. build.rs makes it into code with Windows' own compiler.
cbuffer Look : register(b0) {
    row_major float4x4 eye; // from the world to the picture that is drawn now: the window, or what the sun sees
};
cbuffer Frame : register(b1) {
    row_major float4x4 sun;
    float4 from; // where the camera is; w: seconds
    float4 light; // the way to the sun; w: how wide one dot of its picture is
    float4 fog; // its colour; w: how far away everything is that colour
};
Texture2D<float> shade : register(t0);
SamplerComparisonState nearer : register(s0);

struct Thing {
    float2 corner : CORNER; // which corner of the block: -1 or 1, for a ball 0
    float2 way : WAY; // out of that corner, 1 long
    float up : UP; // 0 at its foot, 1 on top
    float4 at : AT; // the middle of its foot; w: how far it is turned
    float4 size : SIZE; // w: radius of its corners, below 0: all round
    float4 color : COLOR; // w: what it is, see below
    float4 more : MORE; // how much narrower it is on top along x and y; lit; how far it leans
};
struct Dot {
    float4 spot : SV_Position;
    float3 at : AT; // in the world
    float3 own : OWN; // from the middle of its foot, before it is turned
    nointerpolation float4 color : COLOR;
    nointerpolation float4 size : SIZE;
    nointerpolation float lit : LIT;
};
static const float HOUSE = 1, GLOWS = 2, SEA = 3, SHALLOW = 4, PLOT = 5, RING = 6;

Dot place(Thing t) {
    float2 k = lerp(1, t.more.xy, t.up), half_ = t.size.xy / 2 * k;
    float2 r = t.size.w < 0 ? half_ : min(t.size.w * k, half_);
    r = any(t.way) ? r : 0; // a flat square goes to its very corners
    float3 own = float3(t.corner * (half_ - r) + t.way * r, t.up * t.size.z), p = own;
    float s, c;
    sincos(t.more.w, s, c); // leans over towards x
    p.xz = float2(p.x * c + p.z * s, p.z * c - p.x * s);
    sincos(t.at.w, s, c);
    p.xy = float2(p.x * c - p.y * s, p.x * s + p.y * c);
    Dot d;
    d.at = p + t.at.xyz;
    d.spot = mul(float4(d.at, 1), eye);
    d.own = own;
    d.color = t.color;
    d.size = t.size;
    d.lit = t.more.z;
    return d;
}

/// How much sun comes through to here: 0 to 1, soft at the edge.
float sunny(float3 at) {
    float3 p = mul(float4(at, 1), sun).xyz;
    float2 uv = float2(p.x, -p.y) / 2 + 0.5;
    if (any(abs(uv - 0.5) > 0.495)) return 1;
    float w, h, all = 0;
    shade.GetDimensions(w, h);
    [unroll] for (int x = -1; x <= 1; x++)
        [unroll] for (int y = -1; y <= 1; y++)
            all += shade.SampleCmpLevelZero(nearer, uv + float2(x, y) * 1.3 / w, p.z);
    return all / 9;
}
float3 lights(float3 color, float3 n, float3 at) {
    float to = saturate(dot(n, light.xyz)) / light.z;
    float day = to > 0.01 ? min(to, 1.15) * sunny(at + n * light.w * 1.6) : 0;
    return color * (lerp(0.42, 0.54, n.z / 2 + 0.5) * float3(0.93, 0.99, 1.08) + 0.47 * day * float3(1.03, 1, 0.93));
}
float3 misty(float3 color, float3 at) {
    float d = length(at - from.xyz) / fog.w;
    return lerp(color, fog.rgb, smoothstep(0.45, 1, d));
}
/// 1 inside of `d` < 0, soft over one dot of the screen.
float inside(float d) {
    return saturate(0.5 - d / max(fwidth(d), 1e-5));
}

float4 solid(Dot d) : SV_Target {
    float3 n = normalize(cross(ddx(d.at), ddy(d.at)));
    n = dot(n, from.xyz - d.at) < 0 ? -n : n;
    float3 color = d.color.rgb;
    float what = d.color.w;
    if (what == HOUSE) {
        // Two windows beside each other on every floor of every wall, where another whole one fits.
        float2 out_ = d.size.xy / 2 - abs(d.own.xy);
        float along = (out_.x < out_.y ? d.own.y : d.own.x) + 0.8, floor_ = floor((d.own.z - 0.2) / 0.95);
        float middle = 0.65 + 0.95 * floor_;
        float2 q = float2(min(abs(along - 0.45), abs(along - 1.15)), abs(d.own.z - middle));
        bool fits = floor_ >= 0 && middle + 0.35 < d.size.z;
        float pane = max(q.x - 0.21, q.y - 0.25), frame = max(q.x - 0.26, q.y - 0.3);
        color *= lerp(0.8, 1, smoothstep(0, 0.7, d.own.z));
        float3 wall = lights(color, n, d.at);
        if (!fits) return float4(misty(wall, d.at), 1);
        float3 glass = lerp(lights(float3(0.17, 0.235, 0.27), n, d.at) * lerp(1.25, 0.85, saturate((d.own.z - middle) * 2 + 0.5)), float3(1, 0.85, 0.47), d.lit);
        wall = lerp(wall, lights(min(color * 1.18, 1), n, d.at), inside(frame));
        return float4(misty(lerp(wall, glass, inside(pane)), d.at), 1);
    }
    return float4(misty(what == GLOWS ? color : lights(color, n, d.at), d.at), 1);
}

float any_(float2 p) {
    return frac(sin(dot(p, float2(127.1, 311.7))) * 43758.5453);
}
/// What lies flat: the sea and what is drawn on the ground, one over the other.
float4 flat_(Dot d) : SV_Target {
    float what = d.color.w, time = from.w;
    float3 color = d.color.rgb;
    float2 half_ = d.size.xy / 2, p = d.own.xy;
    float a = 1;
    if (what == SEA) {
        // Short strokes that come and go, across the first look of the camera.
        float2 q = float2(d.at.x - d.at.y, d.at.x + d.at.y) * 0.7071;
        q.x += time * 0.12;
        float row = floor(q.y / 1.7);
        q.x += any_(float2(row, 3)) * 9;
        float2 cell = float2(floor(q.x / 6.5), row);
        float2 in_ = float2(frac(q.x / 6.5) * 6.5, (frac(q.y / 1.7) - 0.5) * 1.7);
        float long_ = 0.5 + 1.1 * any_(cell + 7), start = 1.8 + any_(cell + 1) * 2.8;
        float2 w = max(fwidth(d.at.xy).x + fwidth(d.at.xy).y, 1e-4).xx;
        float bend = in_.y + (any_(cell + 5) - 0.5) * 0.9;
        float dist = length(float2(max(abs(in_.x - start) - long_, 0), bend)) - 0.035;
        float there = any_(cell) < 0.42 ? 0.5 + 0.5 * sin(time * 0.6 + any_(cell + 2) * 6.28) : 0;
        color += float3(0.045, 0.07, 0.08) * there * saturate(0.5 - dist / w.x) * saturate(0.16 / w.x);
        color = lerp(color * 0.72, color, sunny(d.at));
    } else if (what == SHALLOW) {
        // How far from the shore, in units: the shore is `lit` in from the edge.
        float2 q = abs(p) - (half_ - d.lit - d.size.w);
        float off = length(max(q, 0)) + min(max(q.x, q.y), 0) - d.size.w;
        float wave = 0.32 + 0.09 * sin(time * 0.9 + p.x * 0.35 + p.y * 0.22);
        float foam = saturate(1 - abs(off - wave) / max(fwidth(off), 0.05)) * 0.35;
        a = 0.62 * pow(saturate(1 - off / d.lit), 1.6);
        a = max(a, foam);
        color = lerp(color * lerp(0.72, 1, sunny(d.at)), float3(0.62, 0.78, 0.82), foam * 1.2);
    } else if (what == PLOT) {
        float2 q = abs(p) - half_ + 0.05;
        float edge = abs(max(q.x, q.y)) - 0.032, along = q.x > q.y ? p.y : p.x;
        a = 0.42 * inside(edge) * saturate((abs(frac(along / 0.4 + 0.25) - 0.5) - 0.12) / max(fwidth(along) / 0.4, 1e-4));
    } else if (what == RING) {
        float r = length(p / half_);
        a = inside(abs(r - 0.88) * half_.x - 0.07);
    }
    return float4(misty(color, d.at), a);
}
