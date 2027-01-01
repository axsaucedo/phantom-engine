#!/bin/bash
# run.sh OUT TARGET ENGINE...: builds the program with each engine and writes what each says to OUT. TARGET is the folder for what is built.
set -u
here=$(realpath "$(dirname "$0")"); mkdir -p "$1" "$2"; bad=0; out=$(realpath "$1"); target=$(realpath "$2"); shift 2
for e in none "$@"; do
    cargo build -q --release --locked --manifest-path "$here/Cargo.toml" --target-dir "$target" $([ "$e" = none ] || echo --features "$e") 2>"$out/$e-build.log" || { bad=1; echo "$e does not build"; tail -30 "$out/$e-build.log"; continue; }
    js=$target/js-$e
    cp "$target/release/js" "$js"
    # macOS lets JavaScriptCore compile to machine code only in a program that says so, as build.sh of the repository does it.
    [ "$(uname)" != Darwin ] || codesign -s - -f --entitlements "$here/../../../../../../e2d.entitlements" "$js" 2>/dev/null
    echo "$e $(wc -c <"$js") bytes" | tee -a "$out/sizes.txt"
    [ "$e" != none ] || continue
    : >"$out/$e.jsonl"
    # The Mac has no timeout of its own.
    limit=$(command -v timeout >/dev/null && echo timeout 240)
    # Each 3 times, since others work on the same machine.
    for app in snake gallery ui moves; do for _ in 1 2 3; do $limit "$js" run $app 2>>"$out/$e.log" | tee -a "$out/$e.jsonl"; done; done
    for what in limits words; do $limit "$js" $what 2>>"$out/$e.log" | tee -a "$out/$e.jsonl"; done
    sort -u -o "$out/$e.log" "$out/$e.log"
done
exit $bad
