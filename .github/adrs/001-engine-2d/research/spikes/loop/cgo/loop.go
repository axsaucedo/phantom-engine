// loop.c in Go, where C draws the frame.
package main

// #cgo CFLAGS: -O3 -DLIBRARY
// #include "../loop.c"
import "C"
import (
	"fmt"
	"os"
	"sort"
	"strconv"
	"syscall"
	"time"
	"unsafe"
)

const W, H = 2352, 1518

func frame(p []byte, i int) { C.frame((*C.uint8_t)(unsafe.Pointer(&p[0])), C.int(i)) }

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
