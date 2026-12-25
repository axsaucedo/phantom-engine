import ctypes, sys, time
add = ctypes.CDLL(sys.argv[1]).add
add.argtypes, add.restype = [ctypes.c_double] * 2, ctypes.c_double
s, n, t = 0.0, 10**6, time.perf_counter()
for i in range(n):
    s = add(s, i)
print("Python ctypes", (time.perf_counter() - t) / n * 1e9, "ns")
