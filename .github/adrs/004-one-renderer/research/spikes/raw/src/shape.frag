// how: the radius, the width of a frame, the sigma of a blur, and 1 for a bar from box.xy to box.zw.
layout(location = 0) in vec2 at;
layout(location = 1) flat in vec4 box_;
layout(location = 2) flat in vec4 from_;
layout(location = 3) flat in vec4 to_;
layout(location = 4) flat in vec4 how_;
layout(location = 0) out vec4 ink;
void main() {
    float d;
    if (how_.w > 0.5) {
        vec2 way = box_.zw - box_.xy, p = at - box_.xy;
        d = length(p - way * clamp(dot(p, way) / max(dot(way, way), 1e-6), 0.0, 1.0)) - how_.x;
    } else {
        vec2 half_ = box_.zw * 0.5, q = abs(at - box_.xy - half_) - half_ + how_.x;
        d = length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - how_.x;
    }
    if (how_.y > 0.0) d = abs(d) - how_.y * 0.5;
    float part = how_.z > 0.0 ? 1.0 / (1.0 + exp(d / how_.z * 1.7)) : clamp(0.5 - d, 0.0, 1.0);
    vec4 c = how_.w > 0.5 ? from_ : mix(from_, to_, clamp((at.x - box_.x) / max(box_.z, 1e-6), 0.0, 1.0));
    ink = vec4(c.rgb, 1.0) * (c.a * part);
}
