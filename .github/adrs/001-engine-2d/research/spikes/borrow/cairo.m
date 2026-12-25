// Cairo and Pango, which are C. Cairo knows no blur and no RGBA: both are ours here.
#include "common.h"
#include <pango/pangocairo.h>

static cairo_surface_t *big, *small, *pic;
static cairo_t *c, *g;
static PangoLayout *text[25];
static uint8_t *to;
static int W, H;
static double K;

static void rgb(cairo_t *c, unsigned v, double a) { cairo_set_source_rgba(c, (v >> 16) / 255., (v >> 8 & 255) / 255., (v & 255) / 255., a); }
static void stop(cairo_pattern_t *p, double at, unsigned v) { cairo_pattern_add_color_stop_rgb(p, at, (v >> 16) / 255., (v >> 8 & 255) / 255., (v & 255) / 255.); }
static void swap(const uint8_t *a, uint8_t *b, int n) { // RGBA to Cairo's BGRA or back
    const uint32_t *p = (void *)a; uint32_t *q = (void *)b;
    for (int i = 0; i < n; i++) q[i] = (p[i] & 0xff00ff00) | (p[i] >> 16 & 255) | (p[i] & 255) << 16;
}
static PangoLayout *lay(const char *s, double size, int bold) {
    PangoLayout *l = pango_cairo_create_layout(c);
    PangoFontDescription *f = pango_font_description_from_string(bold ? "Helvetica Neue Bold" : "Helvetica Neue");
    pango_font_description_set_absolute_size(f, size * PANGO_SCALE);
    pango_layout_set_font_description(l, f);
    pango_layout_set_text(l, s, -1);
    return l;
}
void start(int w, int h, double k, uint8_t *out) {
    W = w, H = h, K = k, to = out;
    big = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, w, h), small = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, w / 4, h / 4);
    c = cairo_create(big), g = cairo_create(small);
    cairo_scale(c, k, k), cairo_scale(g, k / 4, k / 4);
    pic = cairo_image_surface_create(CAIRO_FORMAT_ARGB32, S.n, S.n);
    swap(S.pic, cairo_image_surface_get_data(pic), S.n * S.n);
    cairo_surface_mark_dirty(pic);
    for (int i = 0; i < 12; i++) text[i] = lay(S.cards[i].title, 32, 1), text[i + 12] = lay(S.cards[i].body, 20, 0);
    text[24] = lay(S.line, S.ls, 0);
}
static void card(cairo_t *c, Card a) {
    cairo_new_sub_path(c);
    cairo_arc(c, a.x + a.w - a.r, a.y + a.r, a.r, -M_PI_2, 0), cairo_arc(c, a.x + a.w - a.r, a.y + a.h - a.r, a.r, 0, M_PI_2);
    cairo_arc(c, a.x + a.r, a.y + a.h - a.r, a.r, M_PI_2, M_PI), cairo_arc(c, a.x + a.r, a.y + a.r, a.r, M_PI, 3 * M_PI_2);
    cairo_close_path(c);
}
static void links(cairo_t *c) {
    for (int i = 0; i < 14; i++) { double *l = S.links[i]; cairo_move_to(c, l[0], l[1]), cairo_curve_to(c, l[2], l[3], l[4], l[5], l[6], l[7]); }
}
static void blur(uint8_t *d, int n, int step, int lines, int next, int r) { // a box, twice, along one direction
    uint8_t row[4096];
    for (int l = 0; l < lines; l++) for (int ch = 0; ch < 4; ch++) for (int twice = 0; twice < 2; twice++) {
        uint8_t *p = d + l * next + ch;
        int sum = 0;
        for (int i = 0; i < n; i++) row[i] = p[i * step];
        for (int i = 0; i < r; i++) sum += row[i];
        for (int i = 0; i < n; i++) sum += (i + r < n ? row[i + r] : 0) - (i > r ? row[i - r - 1] : 0), p[i * step] = sum / (2 * r + 1);
    }
}
static void words(PangoLayout *l, double x, double foot) {
    cairo_move_to(c, x, foot - pango_layout_get_baseline(l) / (double)PANGO_SCALE);
    pango_cairo_show_layout(c, l);
}
void frame(double t, int effect) {
    double d = -t * 45;
    cairo_pattern_t *neon = cairo_pattern_create_linear(d, d, d + 450, d + 450);
    stop(neon, 0, 0x00b0ff), stop(neon, .33, 0xff5e87), stop(neon, .67, 0xa870ff), stop(neon, 1, 0x00b0ff);
    cairo_pattern_set_extend(neon, CAIRO_EXTEND_REPEAT);
    rgb(c, S.ground, 1), cairo_paint(c);
    cairo_set_operator(g, CAIRO_OPERATOR_CLEAR), cairo_paint(g), cairo_set_operator(g, CAIRO_OPERATOR_OVER);
    cairo_set_source(g, neon), cairo_set_line_width(g, 12);
    links(g);
    for (int i = 0; i < 12; i++) card(g, S.cards[i]);
    cairo_stroke(g);
    cairo_surface_flush(small);
    int sw = W / 4, sh = H / 4, stride = cairo_image_surface_get_stride(small), r = 4 * K + .5;
    uint8_t *px = cairo_image_surface_get_data(small);
    blur(px, sw, 4, sh, stride, r), blur(px, sh, stride, sw, 4, r);
    cairo_surface_mark_dirty(small);
    cairo_save(c);
    cairo_scale(c, 4 / K, 4 / K), cairo_set_source_surface(c, small, 0, 0), cairo_set_operator(c, CAIRO_OPERATOR_ADD), cairo_paint(c);
    cairo_restore(c);
    cairo_set_source(c, neon), cairo_set_line_width(c, 4), links(c), cairo_stroke(c);
    for (int i = 0; i < 200; i++) {
        Dot o = S.dots[i];
        rgb(c, o.c, o.a), cairo_arc(c, o.x + 6 * sin(t * 2 + i), o.y, o.r, 0, 2 * M_PI), cairo_fill(c);
    }
    for (int i = 0; i < 500; i++) cairo_line_to(c, S.path[i][0], S.path[i][1]);
    cairo_close_path(c), rgb(c, S.fill, S.alpha), cairo_fill_preserve(c);
    rgb(c, S.stroke, 1), cairo_set_line_width(c, S.width), cairo_set_dash(c, S.dash, 2, 0), cairo_stroke(c), cairo_set_dash(c, 0, 0, 0);
    cairo_save(c);
    cairo_translate(c, S.px, S.py), cairo_rotate(c, S.pt), cairo_scale(c, S.ps, S.ps), cairo_set_source_surface(c, pic, -S.n / 2, -S.n / 2), cairo_paint(c);
    cairo_restore(c);
    for (int i = 0; i < 12; i++) {
        Card a = S.cards[i];
        cairo_pattern_t *p = cairo_pattern_create_linear(0, a.y, 0, a.y + a.h);
        stop(p, 0, a.top), stop(p, 1, a.bottom);
        card(c, a), cairo_set_source(c, p), cairo_fill_preserve(c), cairo_pattern_destroy(p);
        cairo_set_source(c, neon), cairo_set_line_width(c, 3), cairo_stroke(c);
        rgb(c, S.ink, 1), words(text[i], a.x + 30, a.y + 70), rgb(c, 0x9d8fbd, 1), words(text[i + 12], a.x + 30, a.y + 120);
    }
    rgb(c, S.ink, 1), words(text[24], S.lx, S.ly);
    cairo_pattern_destroy(neon);
    cairo_surface_flush(big);
    swap(cairo_image_surface_get_data(big), to, W * H);
}
