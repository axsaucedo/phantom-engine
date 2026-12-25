package main

// #cgo CFLAGS: -O3
// #include "../calls.c"
import "C"
import (
	"fmt"
	"time"
)

func main() {
	s, n, t := C.double(0), 10000000, time.Now()
	for i := 0; i < n; i++ {
		s = C.add(s, C.double(i))
	}
	fmt.Println("Go cgo", float64(time.Since(t).Nanoseconds())/float64(n), "ns", s > 0)
}
