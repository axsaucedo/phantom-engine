#!/bin/sh
# Builds e2d: build.sh build, or another verb of cargo. It never reaches the network. build.sh setup fetches what is missing, once, and is the only one that does.
set -e
root=$(dirname "$(realpath "$0")")
got=$root/tmp
# A worktree takes the parts of the main checkout.
[ -d "$got/resolve/home/registry" ] || { main=$(git -C "$root" rev-parse --path-format=absolute --git-common-dir 2>/dev/null) && [ -d "$main/../tmp/resolve/home/registry" ] && got=$(realpath "$main/../tmp"); } || :
export CARGO_HOME="$got/resolve/home"
skia="skia-binaries-3efd44b091e3bab76a56-aarch64-apple-darwin-ganesh-gl-jpegd-jpege-metal-pdf-svg-textlayout.tar.gz"
sum=368714e779d5d5d225126afb9740a72909449ce76b80696f84bde8cc843ccb78
verb=${1:-build}
[ $# -gt 0 ] && shift

if [ "$verb" = setup ]; then
    [ "$(uname -sm)" = "Darwin arm64" ] || { echo "e2d needs a Mac with an Apple chip"; exit 1; }
    xcrun --show-sdk-path >/dev/null 2>&1 || { echo "Xcode's command line tools are missing: xcode-select --install"; exit 1; }
    command -v cargo >/dev/null || { echo "Rust is missing: https://rustup.rs"; exit 1; }
    if [ ! -f "$got/downloads/skia/$skia" ] || ! cargo fetch -q --locked --offline --target aarch64-apple-darwin --manifest-path "$root/Cargo.toml" 2>/dev/null; then
        [ "$CARGO_NET_OFFLINE" != true ] || { echo "Parts are missing, and CARGO_NET_OFFLINE forbids to fetch them"; exit 1; }
        echo "Fetching Skia (16 MB, github.com/rust-skia) and the crates of Cargo.lock (crates.io) into $got"
        mkdir -p "$got/downloads/skia"
        if [ ! -f "$got/downloads/skia/$skia" ]; then
            curl -fL --output "$got/downloads/skia/part" "https://github.com/rust-skia/skia-binaries/releases/download/0.159.0/$skia"
            echo "$sum  $got/downloads/skia/part" | shasum -a 256 -c - >/dev/null || { rm "$got/downloads/skia/part"; echo "Skia is not the file that was expected, and is thrown away"; exit 1; }
            mv "$got/downloads/skia/part" "$got/downloads/skia/$skia"
        fi
        cargo fetch --locked --target aarch64-apple-darwin --manifest-path "$root/Cargo.toml"
    fi
    echo "all is there for make build"
    python3 -c 'import numpy, PIL' 2>/dev/null || echo "make test also needs numpy and Pillow: python3 -m pip install numpy pillow"
    exit 0
fi

[ -f "$got/downloads/skia/$skia" ] && [ -d "$CARGO_HOME/registry" ] || { echo "Parts are missing. make setup fetches them once, about 25 MB"; exit 1; }
# With the key left open the build has to ask for just the file that rust-skia offers. If it asks for another one, it would fetch the source of Skia instead, so
# the network leads nowhere here.
export CARGO_NET_OFFLINE=true SKIA_BINARIES_URL="file://$got/downloads/skia/skia-binaries-{key}.tar.gz" https_proxy=http://127.0.0.1:9 http_proxy=http://127.0.0.1:9
cargo "$verb" -q -j2 --release --offline --manifest-path "$root/Cargo.toml" --target-dir "$root/tmp/target" "$@"
# macOS lets JavaScript be compiled to machine code only in a program that says so, which makes scripts about ten times as fast.
[ "$verb" != build ] || codesign -s - -f --entitlements "$root/e2d.entitlements" "$root/tmp/target/release/e2d" 2>/dev/null
