// loop.c in Swift.
import Foundation
let W = 2352, H = 1518

func frame(_ p: UnsafeMutablePointer<UInt8>, _ i: Int) {
    for y in 0..<H {
        for x in 0..<W {
            var v = Float(x + y + 8 * i) / 900
            v = abs(2 * (v - Float(Int32(v))) - 1)
            let q = p + (y * W + x) * 4
            q[0] = UInt8(13 + 77 * v); q[1] = UInt8(7 + 33 * v); q[2] = UInt8(24 + 136 * v); q[3] = 255
        }
    }
    let colours: [SIMD3<Float>] = [[0, 176, 255], [255, 94, 135], [168, 112, 255]]
    for j in 0..<1000 {
        let x = Float(j * 37 % W) + 40 * sin(Float(i) / 20 + Float(j)), y = Float(j * 91 % H) + 40 * cos(Float(i) / 25 + Float(j)), c = colours[j % 3]
        var v = Int(max(0, y - 7))
        while Float(v) < min(Float(H), y + 8) {
            var u = Int(max(0, x - 7))
            while Float(u) < min(Float(W), x + 8) {
                let dx = Float(u) - x, dy = Float(v) - y, k = min(1, max(0, 6.5 - (dx * dx + dy * dy).squareRoot())) * 0.8, q = p + (v * W + u) * 4
                for n in 0..<3 { q[n] = UInt8(Float(q[n]) + (c[n] - Float(q[n])) * k) }
                u += 1
            }
            v += 1
        }
    }
}
func now() -> Double { Double(clock_gettime_nsec_np(CLOCK_MONOTONIC)) / 1e6 }
let n = Int(CommandLine.arguments[1])!, fd = open(CommandLine.arguments[2], O_RDWR | O_CREAT, 0o644)
ftruncate(fd, off_t(W * H * 4))
let p = mmap(nil, W * H * 4, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0)!.assumingMemoryBound(to: UInt8.self)
if n == 0 { frame(p, 0); exit(0) }
var ms: [Double] = []
let c = clock()
for i in 0..<n { let t = now(); frame(p, i); ms.append(now() - t) }
let used = Double(clock() - c) / 1e3 / Double(n)
ms.sort()
print(String(format: "{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}", ms[n / 2], ms[n * 95 / 100], used))
