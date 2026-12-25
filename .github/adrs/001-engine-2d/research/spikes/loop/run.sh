#!/bin/sh
# run.sh build, or run.sh NAME FRAMES OUT. Everything it makes and caches goes into tmp of this checkout, and nothing is fetched.
here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
bin=$root/tmp/loop
export DENO_DIR="$root/tmp/deno" DENO_NO_UPDATE_CHECK=1
deno="/opt/homebrew/bin/deno run --quiet --no-config --no-lock --no-remote --no-npm --no-prompt --no-check"
case $1 in
build)
    set -e
    mkdir -p "$bin"
    export GOCACHE="$root/tmp/go-cache" GOPATH="$root/tmp/go" GOPROXY=off GOFLAGS=-mod=mod GOTOOLCHAIN=local GO111MODULE=off GOTELEMETRY=off
    clang -O3 "$here/loop.c" -o "$bin/c"
    clang -O3 -DLIBRARY -shared "$here/loop.c" -o "$bin/libframe.dylib"
    rustc --edition 2024 -C opt-level=3 "$here/loop.rs" -o "$bin/rust"
    /opt/homebrew/bin/go build -o "$bin/go" "$here/go/loop.go"
    /opt/homebrew/bin/go build -o "$bin/cgo" "$here/cgo/loop.go"
    /opt/homebrew/bin/go build -o "$bin/calls-go" "$here/calls/calls.go"
    swiftc -O "$here/loop.swift" -o "$bin/swift" -module-cache-path "$root/tmp/swift-cache"
    /opt/homebrew/bin/zig build-obj "$here/loop.zig" -O ReleaseFast -lc -femit-bin="$bin/zig.o" --cache-dir "$root/tmp/zig-cache" --global-cache-dir "$root/tmp/zig-cache"
    clang "$bin/zig.o" -o "$bin/zig" # Zig 0.15.2 cannot link against the system library of this macOS itself
    swiftc -Ounchecked "$here/loop.swift" -o "$bin/swift-unchecked" -module-cache-path "$root/tmp/swift-cache"
    clang -O3 -DLIBRARY -shared "$here/calls.c" -o "$bin/libcalls.dylib"
    ;;
calls)
    "$bin/calls-go"
    /opt/homebrew/bin/luajit "$here/calls.lua" "$bin/libcalls.dylib"
    $deno --allow-ffi "$here/calls.ts" "$bin/libcalls.dylib"
    python3 "$here/calls.py" "$bin/libcalls.dylib"
    ;;
deno) shift; exec $deno --allow-read="$2" --allow-write="$2" "$here/loop.ts" "$@" ;;
deno-map) shift; exec $deno --allow-read="$2" --allow-write="$2" --allow-ffi "$here/loop.ts" "$@" map ;;
lua) shift; exec /opt/homebrew/bin/luajit "$here/loop.lua" "$@" ;;
java) shift; exec java "$here/Loop.java" "$@" ;;
numpy) shift; exec python3 "$here/loop.py" "$@" ;;
pillow) shift; exec python3 "$here/loop.py" "$@" pillow ;;
*) name=$1; shift; exec "$bin/$name" "$@" ;;
esac
