// The loop that every language here runs: 60 frames of a gradient that moves and 1000 dots with soft edges, into a memory map.
// Every pixel is worked out in floating point each time, on one core, in the plainest way the language has. Arguments: FRAMES OUT
#include <fcntl.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <time.h>
#include <unistd.h>
enum { W = 2352, H = 1518 };

void frame(uint8_t *restrict p, int i) {
    static const float a[3] = {13, 7, 24}, b[3] = {90, 40, 160}, c[3][3] = {{0, 176, 255}, {255, 94, 135}, {168, 112, 255}};
    for (int y = 0; y < H; y++) for (int x = 0; x < W; x++) {
        float v = (float)(x + y + 8 * i) / 900;
        v = fabsf(2 * (v - (float)(int)v) - 1);
        uint8_t *q = p + (y * W + x) * 4;
        q[0] = a[0] + (b[0] - a[0]) * v, q[1] = a[1] + (b[1] - a[1]) * v, q[2] = a[2] + (b[2] - a[2]) * v, q[3] = 255;
    }
    for (int j = 0; j < 1000; j++) {
        float x = j * 37 % W + 40 * sinf(i / 20.f + j), y = j * 91 % H + 40 * cosf(i / 25.f + j);
        for (int v = fmaxf(0, y - 7); v < fminf(H, y + 8); v++) for (int u = fmaxf(0, x - 7); u < fminf(W, x + 8); u++) {
            float k = fminf(1, fmaxf(0, 6.5f - sqrtf((u - x) * (u - x) + (v - y) * (v - y)))) * .8f;
            uint8_t *q = p + (v * W + u) * 4;
            for (int n = 0; n < 3; n++) q[n] = q[n] + (c[j % 3][n] - q[n]) * k;
        }
    }
}
#ifndef LIBRARY
static double now(void) { return clock_gettime_nsec_np(CLOCK_MONOTONIC) / 1e6; }
static double cpu(void) { struct rusage r; getrusage(RUSAGE_SELF, &r); return (r.ru_utime.tv_sec + r.ru_stime.tv_sec) * 1e3 + (r.ru_utime.tv_usec + r.ru_stime.tv_usec) / 1e3; }
static int up(const void *a, const void *b) { return *(double *)a > *(double *)b ? 1 : -1; }
int main(int argc, char **argv) {
    int n = atoi(argv[1]), fd = open(argv[2], O_RDWR | O_CREAT, 0644);
    ftruncate(fd, W * H * 4);
    uint8_t *p = mmap(0, W * H * 4, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    if (!n) return frame(p, 0), 0;
    double ms[1000], c = cpu();
    for (int i = 0; i < n; i++) { double a = now(); frame(p, i); ms[i] = now() - a; }
    c = (cpu() - c) / n;
    qsort(ms, n, 8, up);
    printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}\n", ms[n / 2], ms[n * 95 / 100], c);
}
#endif
