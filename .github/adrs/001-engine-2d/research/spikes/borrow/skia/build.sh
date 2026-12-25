#!/bin/sh
# Builds with the crates and the archive that were fetched with the owner's word, and nothing else: cargo is offline, and the archive is a file.
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
got=tmp
export CARGO_HOME=$got/resolve/home CARGO_NET_OFFLINE=true
export SKIA_BINARIES_URL=file://$(ls $got/downloads/skia/skia-binaries-*.tar.gz)
cargo build -q -j2 --release --offline --manifest-path "$here/Cargo.toml" --target-dir "$root/tmp/skia-target" "$@"
