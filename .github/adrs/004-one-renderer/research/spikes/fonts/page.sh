#!/bin/sh
# page.sh MD_EDITOR FLEXIBLE FONTS OUT: scene A in the free fonts by Skia, in Apple's by Core Text, and the same page by the md-editor of today, side by side.
# MD_EDITOR is its sources, built here. FLEXIBLE is the program of spikes/flexible with skia and apple. Needs Pillow.
set -e
here=$(realpath "$(dirname "$0")"); mkdir -p "$4"
cargo build --release --offline --quiet --manifest-path "$1/Cargo.toml"
cp "$here/../scenes/a.md" "$4/a.md"
"$1/target/release/md-editor" -M --keys "" --size 88x56 --shot "$4/md-editor-a.png" "$4/a.md"
"$2" raster "$3" "$4" 0 >"$4/page.jsonl"
"$2" apple "$3" "$4" 0 >>"$4/page.jsonl"
python3 - "$4" <<'P'
import sys
from PIL import Image
all = [Image.open(f"{sys.argv[1]}/{n}-a.png").convert("RGBA") for n in ("raster", "apple", "md-editor")]
w = Image.new("RGBA", (sum(i.width for i in all) + 40, max(i.height for i in all)), "#000")
x = 0
for i in all: w.alpha_composite(i, (x, 0)); x += i.width + 20
w.convert("RGB").save(f"{sys.argv[1]}/beside.png"); print("free fonts by Skia, Apple's by Core Text, md-editor of today:", f"{sys.argv[1]}/beside.png")
P
