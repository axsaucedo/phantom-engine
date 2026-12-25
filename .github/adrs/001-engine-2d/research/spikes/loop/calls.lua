local ffi = require "ffi"
ffi.cdef "double add(double, double);"
local C, n = ffi.load(arg[1]), 1e8
local t, s = os.clock(), 0
for i = 1, n do s = C.add(s, i) end
print("LuaJIT ffi, compiled", (os.clock() - t) / n * 1e9 .. " ns")
jit.off() jit.flush()
local function slow() for i = 1, 1e6 do s = C.add(s, i) end end
t = os.clock() slow()
print("LuaJIT ffi, interpreted", (os.clock() - t) / 1e6 * 1e9 .. " ns")
