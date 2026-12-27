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
# Skia has a build of its own, with what was fetched for it.
sh "$here/skia/build.sh"
cp "$root/tmp/skia-target/release/skia" "$out/skia"
# vello_cpu likewise, and Blend2D from its source.
sh "$here/vello/build.sh"
blend=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/tmp/downloads/blend2d
[ -f "$root/tmp/blend2d/libblend2d.a" ] || { cmake -S $blend -B "$root/tmp/blend2d" -DCMAKE_BUILD_TYPE=Release -DBLEND2D_STATIC=ON && cmake --build "$root/tmp/blend2d" -j2; } >/dev/null
clang $mac -DBL_STATIC -I $blend "$here/blend.m" "$root/tmp/blend2d/libblend2d.a" -lc++ -o "$out/blend"
