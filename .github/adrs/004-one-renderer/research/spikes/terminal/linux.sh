#!/bin/bash
# linux.sh OUT: the probe in kitty and then in Ghostty, on a display without a screen. Each that fails leaves its log and lets the other go on.
set -u
here=$(realpath "$(dirname "$0")"); mkdir -p "$1"; out=$(realpath "$1"); work=$(mktemp -d)
export LIBGL_ALWAYS_SOFTWARE=1 GDK_BACKEND=x11 GSK_RENDERER=gl
sudo apt-get update -qq
sudo apt-get install -y -qq xvfb imagemagick mesa-utils libegl1 libgl1-mesa-dri dbus-x11 fonts-dejavu-core minisign libxkbcommon-x11-0 libxcb-xkb1 >/dev/null
Xvfb :7 -screen 0 1600x1000x24 +extension GLX >"$out/xvfb.log" 2>&1 & xvfb=$!
export DISPLAY=:7; sleep 2
# Folders of each kind: a disk, memory, and one that does not write down when a file was read.
sudo mkdir -p /mnt/noatime && sudo mount -t tmpfs -o noatime,mode=1777 tmpfs /mnt/noatime
folders="/tmp/pictures /dev/shm/pictures /mnt/noatime/pictures"
{ uname -a; glxinfo -B 2>&1 | grep -E 'renderer|core profile version'; for f in /tmp /dev/shm /mnt/noatime; do findmnt -n -T $f -o TARGET,FSTYPE,OPTIONS; done; } >"$out/machine.txt"

watch() { # NAME COMMAND...: runs until the probe has written its file, for 3 minutes at most
    local name=$1; shift
    "$@" >"$out/$name.log" 2>&1 & local pid=$!
    for _ in $(seq 180); do [ -s "$out/$name.json" ] && break; kill -0 $pid 2>/dev/null || break; sleep 1; done
    sleep 1; [ -s "$out/$name.json" ] || import -window root "$out/$name-stuck.png"
    kill $pid 2>/dev/null; wait $pid 2>/dev/null
}

kitty=0.51.1
curl -fsSL -o "$work/kitty.txz" https://github.com/kovidgoyal/kitty/releases/download/v$kitty/kitty-$kitty-x86_64.txz
echo "d309be978f017dbdcccae175d281092fefe7c8bc64478fa620581604ab0b53c0  $work/kitty.txz" | sha256sum -c - >"$out/kitty-fetch.log" 2>&1 && mkdir "$work/kitty" && tar -xJf "$work/kitty.txz" -C "$work/kitty" &&
    watch kitty "$work/kitty/bin/kitty" --config NONE -o remember_window_size=no -o initial_window_width=1500 -o initial_window_height=900 -o shell_integration=disabled python3 "$here/probe.py" "$out" kitty $folders

# Ghostty gives no program for Linux, only its source. So it is built, with the Zig that it asks for.
ghostty=1.4.0 zig=0.17.0
(
    set -e
    sudo apt-get install -y -qq libgtk-4-dev libadwaita-1-dev gettext libxml2-utils pkg-config >/dev/null
    curl -fsSL -o "$work/zig.txz" https://ziglang.org/download/$zig/zig-x86_64-linux-$zig.tar.xz
    echo "1cbe9df9f27e6b78d14ccbca43b6703a404ef79ef1c463de901d7f088d4e2026  $work/zig.txz" | sha256sum -c -
    mkdir "$work/zig" "$work/ghostty"; tar -xJf "$work/zig.txz" -C "$work/zig" --strip-components=1
    for f in tar.gz tar.gz.minisig; do curl -fsSL -o "$work/ghostty.$f" https://release.files.ghostty.org/$ghostty/ghostty-$ghostty.$f; done
    minisign -Vm "$work/ghostty.tar.gz" -x "$work/ghostty.tar.gz.minisig" -P RWQlAjJC23149WL2sEpT/l0QKy7hMIFhYdQOFy0Z7z7PbneUgvlsnYcV
    tar -xzf "$work/ghostty.tar.gz" -C "$work/ghostty" --strip-components=1; cd "$work/ghostty"
    timeout 30m "$work/zig/zig" build -Doptimize=ReleaseFast -fno-sys=gtk4-layer-shell
) >"$out/ghostty-build.log" 2>&1
echo "the build of Ghostty ended with $?, after $SECONDS seconds in all" | tee -a "$out/machine.txt"
if [ -x "$work/ghostty/zig-out/bin/ghostty" ]; then
    # The library that it built for itself lies beside it.
    export LD_LIBRARY_PATH=$work/ghostty/zig-out/lib
    watch ghostty dbus-run-session "$work/ghostty/zig-out/bin/ghostty" --config-default-files=false --window-decoration=none --window-width=120 --window-height=36 --gtk-single-instance=false -e python3 "$here/probe.py" "$out" ghostty $folders
else
    tail -40 "$out/ghostty-build.log"
fi
kill $xvfb
tail -n +1 "$out"/machine.txt "$out"/*.json
