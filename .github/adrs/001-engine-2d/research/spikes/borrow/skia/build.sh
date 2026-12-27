#!/bin/sh
# Builds with the crates and the archive that were fetched with the owner's word, and nothing else: cargo is offline, and the archive is a file.
set -e
here=$(dirname "$(realpath "$0")")
root=$(git -C "$here" rev-parse --show-toplevel)
got=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/tmp
# Metal's bindings are in the cargo of this Mac and not among what was fetched, so a home of our own holds both.
home=$root/tmp/home index=index.crates.io-1949cf8c6b5b557f
if [ ! -d "$home" ]; then
    cp -Rc $got/resolve/home "$home"
    for c in objc2-0.6.5 objc2-encode-4.1.0 objc2-foundation-0.3.2 objc2-metal-0.3.2 objc2-core-foundation-0.3.2 block2-0.6.2 dispatch2-0.3.1; do cp ~/.cargo/registry/cache/$index/$c.crate "$home/registry/cache/$index/"; done
    mkdir -p "$home/registry/index/$index/.cache/bl/oc"
    cp ~/.cargo/registry/index/$index/.cache/bl/oc/block2 "$home/registry/index/$index/.cache/bl/oc/"
    cp ~/.cargo/registry/index/$index/.cache/ob/jc/objc2* "$home/registry/index/$index/.cache/ob/jc/"
fi
export CARGO_HOME=$home CARGO_NET_OFFLINE=true
export SKIA_BINARIES_URL=file://$(ls $got/downloads/skia/skia-binaries-*.tar.gz)
cargo build -q -j2 --release --offline --manifest-path "$here/Cargo.toml" --target-dir "$root/tmp/skia-target" "$@"
