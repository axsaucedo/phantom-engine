#!/bin/sh
# Builds e2d with the crates and the Skia archive that were fetched with the owner's word, and nothing else: cargo is offline, and the archive is a file.
set -e
root=$(dirname "$(realpath "$0")")
got=tmp
export CARGO_HOME=$got/resolve/home CARGO_NET_OFFLINE=true
# Metal's bindings are in the cargo of this Mac and not among what was fetched.
index=index.crates.io-1949cf8c6b5b557f
for c in objc2-0.6.5 objc2-encode-4.1.0 objc2-foundation-0.3.2 objc2-metal-0.3.2 objc2-core-foundation-0.3.2 block2-0.6.2 dispatch2-0.3.1; do
    [ -f "$CARGO_HOME/registry/cache/$index/$c.crate" ] || cp "$HOME/.cargo/registry/cache/$index/$c.crate" "$CARGO_HOME/registry/cache/$index/"
done
for f in bl/oc/block2 ob/jc; do
    [ -e "$CARGO_HOME/registry/index/$index/.cache/$f" ] || { mkdir -p "$(dirname "$CARGO_HOME/registry/index/$index/.cache/$f")"; cp -R "$HOME/.cargo/registry/index/$index/.cache/$f" "$CARGO_HOME/registry/index/$index/.cache/$f"; }
done
# With the key left open the build has to ask for just the file that rust-skia offers, or it fails here as it would for a stranger.
export SKIA_BINARIES_URL="file://$got/downloads/skia/skia-binaries-{key}.tar.gz"
verb=${1:-build}
[ $# -gt 0 ] && shift
cargo "$verb" -q -j2 --release --offline --manifest-path "$root/Cargo.toml" --target-dir "$root/tmp/target" "$@"
# macOS lets JavaScript be compiled to machine code only in a program that says so, which makes scripts about ten times as fast.
[ "$verb" != build ] || codesign -s - -f --entitlements "$root/e2d.entitlements" "$root/tmp/target/release/e2d" 2>/dev/null
