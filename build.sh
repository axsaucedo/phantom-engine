#!/bin/sh
# Builds e2d into tmp/target. Cargo fetches the crates and the built Skia that skia-safe names.
# With E2D_VENDOR=DIR nothing is fetched: the crates come from DIR/resolve/home, which is a CARGO_HOME, and Skia from the archive in DIR/downloads/skia.
set -e
root=$(dirname "$(realpath "$0")")
if [ -n "$E2D_VENDOR" ]; then
    export CARGO_HOME=$E2D_VENDOR/resolve/home CARGO_NET_OFFLINE=true
    export SKIA_BINARIES_URL=file://$(ls "$E2D_VENDOR"/downloads/skia/skia-binaries-*.tar.gz)
    offline=--offline
fi
verb=${1:-build}
[ $# -gt 0 ] && shift
cargo "$verb" -q -j2 --release $offline --manifest-path "$root/Cargo.toml" --target-dir "$root/tmp/target" "$@"
# macOS lets JavaScript be compiled to machine code only in a program that says so, which makes scripts about ten times as fast.
[ "$verb" != build ] || codesign -s - -f --entitlements "$root/e2d.entitlements" "$root/tmp/target/release/e2d" 2>/dev/null
