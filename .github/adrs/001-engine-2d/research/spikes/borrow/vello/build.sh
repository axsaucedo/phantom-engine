#!/bin/sh
# Builds vello_cpu with the crates that were fetched with the owner's word. Offline.
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
export CARGO_HOME=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/tmp/resolve/home CARGO_NET_OFFLINE=true
cargo build -q -j2 --release --offline --manifest-path "$here/Cargo.toml" --target-dir "$root/tmp/vello-target" "$@"
mkdir -p "$root/tmp/borrow"
cp "$root/tmp/vello-target/release/vello" "$root/tmp/borrow/vello"
