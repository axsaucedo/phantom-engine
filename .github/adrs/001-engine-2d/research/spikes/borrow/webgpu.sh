#!/bin/sh
# webgpu.ts with the least rights: read this folder, write one file, no network. Same arguments as the others.
here=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
export DENO_DIR="$root/tmp/deno" DENO_NO_UPDATE_CHECK=1
exec /opt/homebrew/bin/deno run --quiet --no-config --no-lock --no-remote --no-npm --no-prompt --no-check --allow-read="$here" --allow-write="$4" "$here/webgpu.ts" "$@"
