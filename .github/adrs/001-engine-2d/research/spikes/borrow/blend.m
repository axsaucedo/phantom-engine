// Blend2D through its C interface, on one thread or, with "4", on four of its own. Letters are left out: the question is how fast it fills and
// strokes. It has no blur and no RGBA: both are ours, as for Cairo.
#include "common.h"
#include <blend2d/blend2d.h>

static BLImageCore big, small, pic;
static BLContextCore c, g;
static uint8_t *to;
static int W, H;
static double K;
static BLContextCreateInfo how;

static uint32_t rgb(unsigned v, double a) { return v | (uint32_t)(a * 255 + .5) << 24; }
static uint8_t *pixels(BLImageCore *i, intptr_t *stride) {
    BLImageData d;
    bl_image_get_data(i, &d);
    *stride = d.stride;
    return d.pixel_data;
}
void start(int w, int h, double k, uint8_t *out) {
    W = w, H = h, K = k, to = out, how.thread_count = atoi(more);
    intptr_t stride;
    bl_image_init_as(&big, w, h, BL_FORMAT_PRGB32), bl_image_init_as(&small, w / 4, h / 4, BL_FORMAT_PRGB32), bl_image_init_as(&pic, S.n, S.n, BL_FORMAT_PRGB32);
    swap(S.pic, pixels(&pic, &stride), S.n * S.n);
    bl_context_init(&c), bl_context_init(&g);
}
static void shades(BLGradientCore *s, double x0, double y0, double x1, double y1, BLExtendMode mode, int n, const double *at, const uint32_t *v) {
    BLLinearGradientValues line = {x0, y0, x1, y1};
    bl_gradient_init_as(s, BL_GRADIENT_TYPE_LINEAR, &line, mode, 0, 0, 0);
    for (int i = 0; i < n; i++) bl_gradient_add_stop_rgba32(s, at[i], v[i]);
}
static void begin(BLContextCore *c, BLImageCore *i, double k) {
    bl_context_begin(c, i, &how);
    bl_context_apply_transform_op(c, BL_TRANSFORM_OP_SCALE, (double[]){k, k});
    bl_context_set_stroke_caps(c, BL_STROKE_CAP_ROUND), bl_context_set_stroke_join(c, BL_STROKE_JOIN_ROUND);
}
/// Blurs the small picture and adds it, large, to the other one.
static void light(double sigma) {
    bl_context_end(&g);
    intptr_t stride;
    uint8_t *px = pixels(&small, &stride);
    int r = sigma * K / 4 * 1.2 + .5; // a box, twice, with about this spread
    blur(px, W / 4, 4, H / 4, stride, r), blur(px, H / 4, stride, W / 4, 4, r);
    bl_context_save(&c, 0);
    bl_context_apply_transform_op(&c, BL_TRANSFORM_OP_RESET, 0);
    bl_context_set_comp_op(&c, BL_COMP_OP_PLUS);
    bl_context_blit_scaled_image_d(&c, &(BLRect){0, 0, W / 4 * 4, H / 4 * 4}, &small, 0);
    bl_context_restore(&c, 0);
}
static void neon_style(BLContextCore *c, double t) {
    BLGradientCore s;
    double d = -t * 45;
    shades(&s, d, d, d + 450, d + 450, BL_EXTEND_MODE_REPEAT, 4, (double[]){0, .33, .67, 1}, (uint32_t[]){0xff00b0ff, 0xffff5e87, 0xffa870ff, 0xff00b0ff});
    bl_context_set_stroke_style(c, &s), bl_gradient_destroy(&s);
}
static void down(double y0, double y1, uint32_t a, uint32_t b) {
    BLGradientCore s;
    shades(&s, 0, y0, 0, y1, BL_EXTEND_MODE_PAD, 2, (double[]){0, 1}, (uint32_t[]){a, b});
    bl_context_set_fill_style(&c, &s), bl_gradient_destroy(&s);
}
static BLPoint none = {0, 0};

static void waves(double t) { // the same numbers as in bench.rs
    unsigned colour[] = {0xa870ff, 0x00b0ff, 0xff5e87};
    BLPathCore top[3];
    BLArc bar[3], track[3];
    for (int i = 0; i < 3; i++) {
        double k = (double[]){.0031, .0042, .0055}[i], phase = i * 2 + (double[]){.8, -1.1, 1.5}[i] * t * 2;
        bl_path_init(&top[i]);
        for (int j = 0; j < 200; j++) {
            double x = -20 + j * 2392 / 199., high = 90 + 70 * sin(x * .002 + t * .7), y = 1080 + i * 88 + high * (.7 * sin(x * k + phase) + .3 * sin(x * k * 2.3 - phase * 1.7));
            if (j) bl_path_line_to(&top[i], x, y); else bl_path_move_to(&top[i], x, y);
        }
        track[i] = bar[i] = (BLArc){450 + i * 726, 440, 230, 230, .75 * M_PI, 1.5 * M_PI};
        bar[i].sweep *= .5 + .45 * sin(t * 1.3 + i * 1.7);
        bl_context_set_stroke_width(&g, 12), bl_context_set_stroke_style_rgba32(&g, rgb(colour[i], 1)), bl_context_stroke_path_d(&g, &none, &top[i]);
        bl_context_set_stroke_width(&g, 32), bl_context_stroke_geometry(&g, BL_GEOMETRY_TYPE_ARC, &bar[i]);
    }
    light(16);
    for (int i = 0; i < 3; i++) {
        bl_context_set_stroke_width(&c, 32);
        bl_context_set_stroke_style_rgba32(&c, 0xff2a1650), bl_context_stroke_geometry(&c, BL_GEOMETRY_TYPE_ARC, &track[i]);
        bl_context_set_stroke_style_rgba32(&c, rgb(colour[i], 1)), bl_context_stroke_geometry(&c, BL_GEOMETRY_TYPE_ARC, &bar[i]);
        BLPathCore under;
        bl_path_init_weak(&under, &top[i]);
        bl_path_line_to(&under, 2372, 1538), bl_path_line_to(&under, -20, 1538), bl_path_close(&under);
        down(1000, 1518, rgb(colour[i], .22), rgb(S.ground, .22)), bl_context_fill_path_d(&c, &none, &under);
        bl_context_set_stroke_width(&c, 5), bl_context_stroke_path_d(&c, &none, &top[i]);
        bl_path_destroy(&under), bl_path_destroy(&top[i]);
    }
}
static void cards(double t) {
    BLPathCore links, shape;
    bl_path_init(&links), bl_path_init(&shape);
    for (int i = 0; i < 14; i++) { double *l = S.links[i]; bl_path_move_to(&links, l[0], l[1]), bl_path_cubic_to(&links, l[2], l[3], l[4], l[5], l[6], l[7]); }
    for (int i = 0; i < 500; i++) if (i) bl_path_line_to(&shape, S.path[i][0], S.path[i][1]); else bl_path_move_to(&shape, S.path[i][0], S.path[i][1]);
    bl_path_close(&shape);
    neon_style(&g, t), neon_style(&c, t), bl_context_set_stroke_width(&g, 12), bl_context_stroke_path_d(&g, &none, &links);
    BLRoundRect box[12];
    for (int i = 0; i < 12; i++) {
        Card a = S.cards[i];
        box[i] = (BLRoundRect){a.x, a.y, a.w, a.h, a.r, a.r};
        bl_context_stroke_geometry(&g, BL_GEOMETRY_TYPE_ROUND_RECT, &box[i]);
    }
    light(12);
    bl_context_set_stroke_width(&c, 4), bl_context_stroke_path_d(&c, &none, &links);
    for (int i = 0; i < 200; i++) {
        Dot o = S.dots[i];
        bl_context_fill_geometry_rgba32(&c, BL_GEOMETRY_TYPE_CIRCLE, &(BLCircle){o.x + 6 * sin(t * 2 + i), o.y, o.r}, rgb(o.c, o.a));
    }
    bl_context_fill_path_d_rgba32(&c, &none, &shape, rgb(S.fill, S.alpha));
    BLArrayCore dash, whole;
    bl_array_init(&dash, BL_OBJECT_TYPE_ARRAY_FLOAT64), bl_array_init(&whole, BL_OBJECT_TYPE_ARRAY_FLOAT64);
    bl_array_append_item(&dash, &S.dash[0]), bl_array_append_item(&dash, &S.dash[1]);
    bl_context_save(&c, 0);
    bl_context_set_stroke_caps(&c, BL_STROKE_CAP_BUTT), bl_context_set_stroke_dash_array(&c, &dash), bl_context_set_stroke_width(&c, S.width);
    bl_context_stroke_path_d_rgba32(&c, &none, &shape, rgb(S.stroke, 1));
    bl_context_restore(&c, 0), bl_context_save(&c, 0);
    bl_context_apply_transform_op(&c, BL_TRANSFORM_OP_TRANSLATE, (double[]){S.px, S.py}), bl_context_apply_transform_op(&c, BL_TRANSFORM_OP_ROTATE, &S.pt);
    bl_context_apply_transform_op(&c, BL_TRANSFORM_OP_SCALE, (double[]){S.ps, S.ps});
    bl_context_blit_image_d(&c, &(BLPoint){-S.n / 2, -S.n / 2}, &pic, 0);
    bl_context_restore(&c, 0);
    bl_context_set_stroke_width(&c, 3);
    for (int i = 0; i < 12; i++) {
        Card a = S.cards[i];
        down(a.y, a.y + a.h, rgb(a.top, 1), rgb(a.bottom, 1)), bl_context_fill_geometry(&c, BL_GEOMETRY_TYPE_ROUND_RECT, &box[i]);
        bl_context_stroke_geometry(&c, BL_GEOMETRY_TYPE_ROUND_RECT, &box[i]);
    }
    bl_path_destroy(&links), bl_path_destroy(&shape), bl_array_destroy(&dash), bl_array_destroy(&whole);
}
void frame(double t, int what) {
    begin(&c, &big, K), begin(&g, &small, K / 4);
    bl_context_fill_all_rgba32(&c, rgb(S.ground, 1)), bl_context_clear_all(&g);
    if (what == 2) waves(t); else cards(t);
    bl_context_end(&c);
    intptr_t stride;
    swap(pixels(&big, &stride), to, W * H);
}
