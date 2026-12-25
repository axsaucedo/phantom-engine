// loop.c in Zig. It reads C's own headers, so it needs no binding.
const c = @cImport({
    @cInclude("fcntl.h");
    @cInclude("stdio.h");
    @cInclude("stdlib.h");
    @cInclude("sys/mman.h");
    @cInclude("time.h");
    @cInclude("unistd.h");
});
const W = 2352;
const H = 1518;

fn frame(p: [*]u8, i: usize) void {
    for (0..H) |y| for (0..W) |x| {
        var v = @as(f32, @floatFromInt(x + y + 8 * i)) / 900;
        v = @abs(2 * (v - @trunc(v)) - 1);
        const q = p + (y * W + x) * 4;
        q[0..4].* = .{ @intFromFloat(13 + 77 * v), @intFromFloat(7 + 33 * v), @intFromFloat(24 + 136 * v), 255 };
    };
    const colours = [3][3]f32{ .{ 0, 176, 255 }, .{ 255, 94, 135 }, .{ 168, 112, 255 } };
    const t: f32 = @floatFromInt(i);
    for (0..1000) |j| {
        const f: f32 = @floatFromInt(j);
        const x = @as(f32, @floatFromInt(j * 37 % W)) + 40 * @sin(t / 20 + f);
        const y = @as(f32, @floatFromInt(j * 91 % H)) + 40 * @cos(t / 25 + f);
        var v = @max(0, @trunc(y - 7));
        while (v < @min(H, y + 8)) : (v += 1) {
            var u = @max(0, @trunc(x - 7));
            while (u < @min(W, x + 8)) : (u += 1) {
                const k = @min(1, @max(0, 6.5 - @sqrt((u - x) * (u - x) + (v - y) * (v - y)))) * 0.8;
                const q = p + (@as(usize, @intFromFloat(v)) * W + @as(usize, @intFromFloat(u))) * 4;
                for (colours[j % 3], 0..) |to, n| {
                    const from: f32 = @floatFromInt(q[n]);
                    q[n] = @intFromFloat(from + (to - from) * k);
                }
            }
        }
    }
}
fn now() f64 {
    return @as(f64, @floatFromInt(c.clock_gettime_nsec_np(c.CLOCK_MONOTONIC))) / 1e6;
}
fn up(a: ?*const anyopaque, b: ?*const anyopaque) callconv(.c) c_int {
    const x: *const f64 = @ptrCast(@alignCast(a));
    const y: *const f64 = @ptrCast(@alignCast(b));
    return if (x.* > y.*) 1 else -1;
}
pub export fn main(_: c_int, argv: [*][*:0]u8) c_int {
    const n: usize = @intCast(c.atoi(argv[1]));
    const fd = c.open(argv[2], c.O_RDWR | c.O_CREAT, @as(c_int, 0o644));
    _ = c.ftruncate(fd, W * H * 4);
    const p: [*]u8 = @ptrCast(c.mmap(null, W * H * 4, c.PROT_READ | c.PROT_WRITE, c.MAP_SHARED, fd, 0));
    if (n == 0) {
        frame(p, 0);
        return 0;
    }
    var ms: [1000]f64 = undefined;
    const used = c.clock();
    for (0..n) |i| {
        const t = now();
        frame(p, i);
        ms[i] = now() - t;
    }
    const each = @as(f64, @floatFromInt(c.clock() - used)) / 1e3 / @as(f64, @floatFromInt(n));
    c.qsort(&ms, n, 8, up);
    _ = c.printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}\n", ms[n / 2], ms[n * 95 / 100], each);
    return 0;
}
