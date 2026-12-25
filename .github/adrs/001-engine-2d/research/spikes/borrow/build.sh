#!/bin/sh
# Builds every renderer into tmp/borrow of this checkout, without a download.
set -e
here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
out=$root/tmp/borrow
mkdir -p "$out"
mac="-O3 -fobjc-arc -framework Foundation"
clang $mac "$here/cairo.m" $(pkg-config --cflags --libs pangocairo) -o "$out/cairo"
clang $mac "$here/quartz.m" -framework CoreGraphics -framework CoreText -framework CoreImage -framework Accelerate -framework Metal -o "$out/quartz"
clang $mac "$here/web.m" -framework AppKit -framework WebKit -o "$out/web"
cargo build -q -j2 --release --offline --manifest-path "$here/../Cargo.toml" --target-dir "$root/tmp/target" --bin borrow
cp "$root/tmp/target/release/borrow" "$out/tiny"
