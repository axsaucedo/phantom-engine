// One box for each shape, a little larger than it, so that its soft edge has room.
layout(location = 0) in vec4 box;
layout(location = 1) in vec4 from;
layout(location = 2) in vec4 to;
layout(location = 3) in vec4 how;
layout(location = 0) out vec2 at;
layout(location = 1) flat out vec4 box_;
layout(location = 2) flat out vec4 from_;
layout(location = 3) flat out vec4 to_;
layout(location = 4) flat out vec4 how_;
void main() {
    vec2 corner = vec2(VERTEX & 1, VERTEX >> 1);
    bool bar = how.w > 0.5;
    vec2 a = bar ? min(box.xy, box.zw) - how.x : box.xy;
    vec2 b = bar ? max(box.xy, box.zw) + how.x : box.xy + box.zw;
    float more = how.z * 3.0 + how.y * 0.5 + 1.0;
    at = mix(a - more, b + more, corner);
    box_ = box; from_ = from; to_ = to; how_ = how;
    gl_Position = vec4(at / SIZE * 2.0 - 1.0, 0.0, 1.0);
}
