-- loop.c in LuaJIT. It declares what it wants of C and calls it, without a binding.
local ffi = require "ffi"
ffi.cdef [[
void *mmap(void *, size_t, int, int, int, int64_t); int open(const char *, int, ...); int ftruncate(int, int64_t);
uint64_t clock_gettime_nsec_np(int);
]]
local W, H, n = 2352, 1518, tonumber(arg[1])
local fd = ffi.C.open(arg[2], 0x202, ffi.cast("int", 420))
ffi.C.ftruncate(fd, W * H * 4)
local p = ffi.cast("uint8_t *", ffi.C.mmap(nil, W * H * 4, 3, 1, fd, 0))
local colours = ffi.new("double[3][3]", {{0, 176, 255}, {255, 94, 135}, {168, 112, 255}})
local abs, max, min, floor, sin, cos, sqrt = math.abs, math.max, math.min, math.floor, math.sin, math.cos, math.sqrt

local function frame(i)
  for y = 0, H - 1 do
    local q = p + y * W * 4
    for x = 0, W - 1 do
      local v = (x + y + 8 * i) / 900
      v = abs(2 * (v - floor(v)) - 1)
      q[0], q[1], q[2], q[3] = 13 + 77 * v, 7 + 33 * v, 24 + 136 * v, 255
      q = q + 4
    end
  end
  for j = 0, 999 do
    local x, y, c = j * 37 % W + 40 * sin(i / 20 + j), j * 91 % H + 40 * cos(i / 25 + j), colours[j % 3]
    for v = floor(max(0, y - 7)), min(H, y + 8) - 1e-9 do
      for u = floor(max(0, x - 7)), min(W, x + 8) - 1e-9 do
        local k, q = min(1, max(0, 6.5 - sqrt((u - x) ^ 2 + (v - y) ^ 2))) * .8, p + (v * W + u) * 4
        for n = 0, 2 do q[n] = q[n] + (c[n] - q[n]) * k end
      end
    end
  end
end
local function now() return tonumber(ffi.C.clock_gettime_nsec_np(6)) / 1e6 end
if n == 0 then frame(0) return end
local ms, c = {}, os.clock()
for i = 0, n - 1 do local t = now() frame(i) ms[i + 1] = now() - t end
c = (os.clock() - c) * 1e3 / n
table.sort(ms)
print(string.format('{"ms":%.2f,"p95":%.2f,"cpu":%.2f}', ms[n / 2 + 1], ms[floor(n * .95) + 1], c))
