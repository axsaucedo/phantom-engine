// loop.c in Go, with the standard library alone.
package main

import (
	"fmt"
	"math"
	"os"
	"sort"
	"strconv"
	"syscall"
	"time"
)

const W, H = 2352, 1518

func frame(p []byte, i int) {
	for y := 0; y < H; y++ {
		row := p[y*W*4:][:W*4]
		for x := 0; x < W; x++ {
			v := float32(x+y+8*i) / 900
			v = 2*(v-float32(int32(v))) - 1
			if v < 0 {
				v = -v
			}
			q := row[x*4:][:4]
			q[0], q[1], q[2], q[3] = uint8(13+77*v), uint8(7+33*v), uint8(24+136*v), 255
		}
	}
	colours := [3][3]float32{{0, 176, 255}, {255, 94, 135}, {168, 112, 255}}
	for j := 0; j < 1000; j++ {
		x := float32(j*37%W) + 40*float32(math.Sin(float64(i)/20+float64(j)))
		y := float32(j*91%H) + 40*float32(math.Cos(float64(i)/25+float64(j)))
		for v := int(max(0, y-7)); float32(v) < min(H, y+8); v++ {
			for u := int(max(0, x-7)); float32(u) < min(W, x+8); u++ {
				dx, dy := float32(u)-x, float32(v)-y
				k := min(1, max(0, 6.5-float32(math.Sqrt(float64(dx*dx+dy*dy))))) * .8
				q := p[(v*W+u)*4:][:4]
				for n, c := range colours[j%3] {
					q[n] = uint8(float32(q[n]) + (c-float32(q[n]))*k)
				}
			}
		}
	}
}

func cpu() float64 {
	var r syscall.Rusage
	syscall.Getrusage(0, &r)
	return float64(r.Utime.Nano()+r.Stime.Nano()) / 1e6
}

func main() {
	n, _ := strconv.Atoi(os.Args[1])
	f, _ := os.OpenFile(os.Args[2], os.O_RDWR|os.O_CREATE, 0644)
	f.Truncate(W * H * 4)
	p, err := syscall.Mmap(int(f.Fd()), 0, W*H*4, 3, syscall.MAP_SHARED)
	if err != nil {
		panic(err)
	}
	if n == 0 {
		frame(p, 0)
		return
	}
	ms, c := make([]float64, n), cpu()
	for i := range ms {
		t := time.Now()
		frame(p, i)
		ms[i] = float64(time.Since(t).Nanoseconds()) / 1e6
	}
	c = (cpu() - c) / float64(n)
	sort.Float64s(ms)
	fmt.Printf("{\"ms\":%.2f,\"p95\":%.2f,\"cpu\":%.2f}\n", ms[n/2], ms[n*95/100], c)
}
