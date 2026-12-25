// What the card draws itself. A shape is a rectangle of pixels with a kind, and each pixel in it works out how far it is from the edge.
// Kinds: 0 the ground, 1 the light of a card, 2 a card, 3 the light of a link, 4 a link, 5 letters.
struct Shape { float4 rect, a, b, what; };
struct Seen { float4 at [[position]]; uint i [[flat]]; };

constant float3 BLUE = float3(0, .69, 1), PINK = float3(1, .369, .529), PURPLE = float3(.659, .439, 1);

// The colour of a line is that of its place, one turn in 450 pixels each way.
float3 neon(float2 p) {
    float t = fract((p.x + p.y) / 900) * 3;
    return t < 1 ? mix(BLUE, PINK, t) : t < 2 ? mix(PINK, PURPLE, t - 1) : mix(PURPLE, BLUE, t - 2);
}
float grain(uint2 p) {
    uint i = (p.x * 73856093u) ^ (p.y * 19349663u);
    return float((i * 0x9e3779b1u) >> 24) / 256;
}
float box(float2 p, float4 b, float r) {
    float2 q = abs(p - b.xy - b.zw / 2) - b.zw / 2 + r;
    return length(max(q, 0)) + min(max(q.x, q.y), 0.0) - r;
}
// How far round the edge of a card the nearest place on it is, 0 to 1 from the top left, corners taken as square.
float round_at(float2 p, float4 b) {
    float2 q = clamp(p - b.xy, 0, b.zw);
    float4 d = float4(q.y, b.z - q.x, b.w - q.y, q.x);
    float m = min(min(d.x, d.y), min(d.z, d.w));
    float s = m == d.x ? q.x : m == d.y ? b.z + q.y : m == d.z ? b.z + b.w + b.z - q.x : 2 * b.z + 2 * b.w - q.y;
    return s / (2 * (b.z + b.w));
}
// Distance to a curve like the one of ink::link, and how far along it.
float2 curve(float2 p, float4 e, float bend) {
    float2 a = e.xy, b = e.xy + float2(bend, 0), c = e.zw - float2(bend, 0), d = e.zw, last = a, best = float2(1e9, 0);
    for (int i = 1; i <= 20; i++) {
        float t = i / 20.0, u = 1 - t;
        float2 q = u * u * u * a + 3 * u * u * t * b + 3 * u * t * t * c + t * t * t * d, v = q - last, w = p - last;
        float k = saturate(dot(w, v) / max(dot(v, v), 1e-4)), far = distance(w, v * k);
        if (far < best.x) best = float2(far, (i - 1 + k) / 20);
        last = q;
    }
    return best;
}
// How far the nearest of the lights is that run along a link, one every 121 pixels.
float apart(float at, float4 b, float head) { return abs(fmod(at * b.z - head + 181.5, 121.0) - 60.5); }
// Light as ink::spread makes it: a tight one and a wide one.
float light(float d) { return .30 * exp(-d * d / 42) + .2 * exp(-d * d / 650); }

vertex Seen place(uint v [[vertex_id]], uint i [[instance_id]], constant float *size [[buffer(0)]], const device Shape *s [[buffer(1)]]) {
    float2 p = s[i].rect.xy + float2(v & 1, v >> 1) * s[i].rect.zw;
    return Seen{float4(p.x / size[0] * 2 - 1, 1 - p.y / size[1] * 2, 0, 1), i};
}

// Colours come out times their cover. Light has no cover, so it is added to what is there.
fragment float4 shape(Seen in [[stage_in]], constant float *size [[buffer(0)]], const device Shape *list [[buffer(1)]], texture2d<float> letters [[texture(0)]]) {
    const device Shape &s = list[in.i];
    float2 p = in.at.xy;
    float alpha = s.what.y, head = s.what.z;
    switch (int(s.what.x)) {
    case 0: {
        float2 q = p / float2(size[0], size[1]);
        float l = max(0.0, 1 - (q.x - .5) * (q.x - .5) * 1.6 - (q.y - .3) * (q.y - .3) * 1.4);
        return float4((mix(float3(6, 3, 13), float3(17, 9, 31), l) + grain(uint2(p)) - .5) / 255, 1);
    }
    case 1: {
        float d = abs(box(p, s.a, s.b.x));
        float3 c = neon(p) * light(d) * alpha;
        if (head >= 0) {
            float behind = fract(head - round_at(p, s.a) + .5) - .5, ahead = max(-behind, 0.0) * 2 * (s.a.z + s.a.w);
            c += mix(PINK, neon(p), smoothstep(.03, .07, behind)) * light(length(float2(d, ahead))) * 2 * smoothstep(.16, .0, behind);
        }
        return float4(c, 0);
    }
    case 2: {
        float d = box(p, s.a, s.b.x), inside = saturate(.5 - d), line = saturate(s.b.y / 2 + .5 - abs(d)) * alpha;
        float3 fill = mix(float3(33, 19, 57), float3(19, 10, 34), (p.y - s.a.y) / s.a.w) / 255, c = neon(p);
        if (head >= 0) {
            float behind = fract(head - round_at(p, s.a)), on = saturate(2.2 - abs(d));
            if (behind < .16) {
                line = max(line, on);
                c = behind < .012 ? float3(1) : behind < .05 ? PINK : c;
            }
        }
        return float4(fill * inside * (1 - line) + c * line, max(inside, line));
    }
    case 3: {
        float2 d = curve(p, s.a, s.b.x);
        float far = apart(d.y, s.b, head);
        return float4(neon(p) * (light(d.x) * alpha + (head >= 0 ? .8 * light(length(float2(d.x, far))) : 0)), 0);
    }
    case 4: {
        float2 d = curve(p, s.a, s.b.x);
        float line = saturate(s.b.y / 2 + .5 - d.x) * alpha, on = head < 0 ? 0 : saturate(3.5 - length(float2(d.x, apart(d.y, s.b, head))));
        return mix(float4(neon(p) * line, line), float4(.945, .918, 1, 1), on);
    }
    default: return letters.read(uint2(p - s.rect.xy + s.a.xy));
    }
}

// Sparks need no list: each works out where it is from its number and the time.
struct Glint { float4 at [[position]]; float2 p; float3 c [[flat]]; };
float part_of(uint i, uint by) {
    i *= by;
    i = (i ^ i >> 15) * 0x2c1b3c6du;
    return float((i ^ i >> 12) >> 8) / 16777216.0;
}
vertex Glint spark(uint v [[vertex_id]], uint i [[instance_id]], constant float *n [[buffer(0)]]) {
    float a = part_of(i + 1, 2654435769u), b = part_of(i + 1, 3242174889u), c = part_of(i + 1, 2447445413u), t = n[2];
    float2 at = float2(fract(a + t * .02 * (c - .5)) * n[0] + 30 * sin(t * .7 + b * 44), fract(b - t * .03 * (.4 + c)) * n[1]);
    float2 q = float2(v & 1, v >> 1) * 2 - 1, p = at + q * 3.5;
    float bright = .55 + .45 * sin(t * 2 + a * 60);
    return Glint{float4(p.x / n[0] * 2 - 1, 1 - p.y / n[1] * 2, 0, 1), q, (c < .33 ? BLUE : c < .66 ? PINK : PURPLE) * bright};
}
fragment float4 glint(Glint in [[stage_in]]) {
    float k = saturate(1 - dot(in.p, in.p));
    return float4(in.c * k * k, 0);
}
