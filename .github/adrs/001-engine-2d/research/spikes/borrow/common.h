// What every renderer in C and Objective-C shares: the scene as plain numbers, the frame in a memory map, and the clock.
// Arguments: SCALE EFFECT FRAMES OUT. FRAMES 0 draws one frame and ends, so that the start can be timed from outside.
#import <Foundation/Foundation.h>
#include <fcntl.h>
#include <math.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <time.h>
#include <unistd.h>

typedef struct { double x, y, w, h, r; unsigned top, bottom; const char *title, *body; } Card;
typedef struct { double x, y, r, a; unsigned c; } Dot;
static struct {
    int w, h, n;
    unsigned ground, fill, stroke, ink;
    Card cards[12];
    double links[14][8], path[500][2], alpha, width, dash[2], px, py, ps, pt, lx, ly, ls;
    Dot dots[200];
    const char *line;
    uint8_t *pic; // n by n pixels of the picture, RGBA
} S;

// "4" and such, what follows OUT.
static const char *more = "";

void start(int w, int h, double k, uint8_t *out); // k: scale of the scene
void frame(double t, int effect);

static unsigned hexa(NSString *s) { return (unsigned)strtoul(s.UTF8String + 1, 0, 16); }
static double now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC) / 1e6; }
static double cpu(void) {
    struct rusage r;
    getrusage(RUSAGE_SELF, &r);
    return (r.ru_utime.tv_sec + r.ru_stime.tv_sec) * 1e3 + (r.ru_utime.tv_usec + r.ru_stime.tv_usec) / 1e3;
}
static int up(const void *a, const void *b) { return *(double *)a > *(double *)b ? 1 : -1; }

// Two things that Cairo and Blend2D lack.
__attribute__((unused)) static void swap(const uint8_t *a, uint8_t *b, int n) { // RGBA to their BGRA or back
    const uint32_t *p = (void *)a; uint32_t *q = (void *)b;
    for (int i = 0; i < n; i++) q[i] = (p[i] & 0xff00ff00) | (p[i] >> 16 & 255) | (p[i] & 255) << 16;
}
__attribute__((unused)) static void blur(uint8_t *d, int n, int step, int lines, int next, int r) { // a box, twice, along one direction
    uint8_t row[4096];
    for (int l = 0; l < lines; l++) for (int ch = 0; ch < 4; ch++) for (int twice = 0; twice < 2; twice++) {
        uint8_t *p = d + l * next + ch;
        int sum = 0;
        for (int i = 0; i < n; i++) row[i] = p[i * step];
        for (int i = 0; i < r; i++) sum += row[i];
        for (int i = 0; i < n; i++) sum += (i + r < n ? row[i + r] : 0) - (i > r ? row[i - r - 1] : 0), p[i * step] = sum / (2 * r + 1);
    }
}

static void load(const char *file) {
    NSDictionary *j = [NSJSONSerialization JSONObjectWithData:[NSData dataWithContentsOfFile:@(file)] options:0 error:nil];
    S.w = [j[@"w"] intValue], S.h = [j[@"h"] intValue], S.ground = hexa(j[@"ground"]);
    int i = 0;
    for (NSDictionary *c in j[@"cards"])
        S.cards[i++] = (Card){[c[@"x"] doubleValue], [c[@"y"] doubleValue], [c[@"w"] doubleValue], [c[@"h"] doubleValue], [c[@"r"] doubleValue],
                              hexa(c[@"top"]), hexa(c[@"bottom"]), strdup([c[@"title"] UTF8String]), strdup([c[@"body"] UTF8String])};
    i = 0;
    for (NSArray *l in j[@"links"]) { for (int k = 0; k < 8; k++) S.links[i][k] = [l[k] doubleValue]; i++; }
    i = 0;
    for (NSDictionary *d in j[@"dots"]) S.dots[i++] = (Dot){[d[@"x"] doubleValue], [d[@"y"] doubleValue], [d[@"r"] doubleValue], [d[@"alpha"] doubleValue], hexa(d[@"fill"])};
    NSDictionary *p = j[@"path"], *q = j[@"picture"], *l = j[@"line"];
    i = 0;
    for (NSArray *a in p[@"points"]) S.path[i][0] = [a[0] doubleValue], S.path[i++][1] = [a[1] doubleValue];
    S.fill = hexa(p[@"fill"]), S.stroke = hexa(p[@"stroke"]), S.alpha = [p[@"alpha"] doubleValue], S.width = [p[@"width"] doubleValue];
    S.dash[0] = [p[@"dash"][0] doubleValue], S.dash[1] = [p[@"dash"][1] doubleValue];
    S.n = [q[@"size"] intValue], S.px = [q[@"x"] doubleValue], S.py = [q[@"y"] doubleValue], S.ps = [q[@"scale"] doubleValue], S.pt = [q[@"turn"] doubleValue];
    S.lx = [l[@"x"] doubleValue], S.ly = [l[@"y"] doubleValue], S.ls = [l[@"size"] doubleValue], S.ink = hexa(l[@"fill"]), S.line = strdup([l[@"text"] UTF8String]);
    S.pic = malloc(S.n * S.n * 4);
    // Rings and squares, so that a wrong filter or a wrong turn shows.
    for (int y = 0; y < S.n; y++) for (int x = 0; x < S.n; x++) {
        double d = hypot(x - S.n / 2, y - S.n / 2);
        uint8_t *o = S.pic + (y * S.n + x) * 4, on = (x / 16 + y / 16) % 2;
        o[0] = 128 + 127 * sin(d / 6), o[1] = on ? 60 : 20, o[2] = 255 - (int)(d / 2), o[3] = 255;
    }
}

#ifndef OWN_MAIN
int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc > 5) more = argv[5];
        double k = atof(argv[1]);
        int effect = atoi(argv[2]), frames = atoi(argv[3]);
        load([[@(__FILE__) stringByDeletingLastPathComponent] stringByAppendingPathComponent:@"scene.json"].UTF8String);
        int w = S.w * k, h = S.h * k, fd = open(argv[4], O_RDWR | O_CREAT, 0644);
        ftruncate(fd, (off_t)w * h * 4);
        uint8_t *out = mmap(0, (size_t)w * h * 4, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
        start(w, h, k, out);
        double *ms = calloc(frames + 1, 8), c = 0;
        for (int i = frames ? -20 : 0; i < (frames ?: 1); i++) @autoreleasepool {
            if (i == 0) c = cpu();
            double a = now();
            frame((i + 20) / 60.0, effect);
            if (i >= 0) ms[i] = now() - a;
        }
        c = (cpu() - c) / (frames ?: 1);
        qsort(ms, frames, 8, up);
        printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}\n", ms[frames / 2], ms[frames * 95 / 100], c);
    }
}
#endif
