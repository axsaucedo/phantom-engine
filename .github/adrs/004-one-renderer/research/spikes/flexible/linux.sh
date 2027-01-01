#!/bin/bash
# linux.sh OUT: builds the program with each backend on a Linux machine, draws the scenes and measures. Without a graphics card Mesa draws Vulkan (lavapipe) and
# OpenGL (llvmpipe) on the processor. A backend that fails leaves its log, and the others go on.
set -u
here=$(realpath "$(dirname "$0")"); mkdir -p "$1"; out=$(realpath "$1"); work=$(mktemp -d); bad=0
sudo apt-get update -qq
sudo apt-get install -y -qq mesa-vulkan-drivers libvulkan1 vulkan-tools libegl1 libgl1-mesa-dri libfontconfig1-dev libfreetype-dev glslc >/dev/null
sh "$here/../raw/shaders.sh"
python3 "$here/../fonts/fetch.py" "$work/fonts" >"$out/fonts.log" 2>&1 || { cat "$out/fonts.log"; exit 1; }
{ uname -a; nproc; grep -m1 'model name' /proc/cpuinfo; rustc --version; vulkaninfo --summary 2>/dev/null | grep -E 'deviceName|driverInfo|apiVersion'; } | tee "$out/machine.txt"

try() { # NAME FEATURES BACKEND...
    local name=$1 features=$2; shift 2
    local began=$SECONDS b
    if ! cargo build --keep-going --release --manifest-path "$here/Cargo.toml" --target-dir "$work/$name" --features "$features" >"$out/build-$name.log" 2>&1; then
        echo "{\"build\":\"$name\",\"failed\":true}" | tee -a "$out/builds.jsonl"; grep -E -A6 '^error' "$out/build-$name.log" | head -40; bad=1; return
    fi
    echo "{\"build\":\"$name\",\"seconds\":$((SECONDS - began)),\"bytes\":$(stat -c %s "$work/$name/release/flexible")}" | tee -a "$out/builds.jsonl"
    ldd "$work/$name/release/flexible" >"$out/libraries-$name.txt"
    for b in "$@"; do timeout 300 "$work/$name/release/flexible" "$b" "$work/fonts" "$out" 120 2>"$out/$b.log" | tee -a "$out/linux.jsonl"; [ "${PIPESTATUS[0]}" = 0 ] || { bad=1; tail -5 "$out/$b.log"; }; done
}
try skia vulkan raster vulkan gl
try soft soft soft
try vello vello vello
try vello-gpu vello-gpu vello-gpu
try raw raw raw-vulkan raw-gl
uptime | tee -a "$out/machine.txt"
exit $bad
