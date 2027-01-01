#!/bin/bash
# linux.sh OUT: the 3 engines on Ubuntu 24.04. JavaScriptCore is the one of WebKitGTK there.
set -u
here=$(realpath "$(dirname "$0")"); mkdir -p "$1"; out=$(realpath "$1"); work=$(mktemp -d)
(sudo apt-get update -qq; sudo apt-get install -y -qq libjavascriptcoregtk-6.0-dev clang) >"$out/apt.log" 2>&1
at=https://github.com/denoland/rusty_v8/releases/download/v158.1.0
for f in librusty_v8_release_x86_64-unknown-linux-gnu.a.gz src_binding_release_x86_64-unknown-linux-gnu.rs; do curl -fsSL -o "$work/$f" $at/$f; done
(cd "$work" && sha256sum -c - <<E
c5182b69b5530da17d086a99deb595509af439cc26cc3612713087ebd75b7894  librusty_v8_release_x86_64-unknown-linux-gnu.a.gz
b983a214c4ae807bb3cf733ac77f252c2c21f00ec32fd145036dc429db21021f  src_binding_release_x86_64-unknown-linux-gnu.rs
E
) 2>&1 | tee "$out/v8-fetch.log"
# Without the right files V8 does not build, and the other 2 go on.
grep -qiE 'fail|no such' "$out/v8-fetch.log" && rm -f "$work"/librusty* "$work"/src_binding*
export RUSTY_V8_ARCHIVE=$work/librusty_v8_release_x86_64-unknown-linux-gnu.a.gz RUSTY_V8_SRC_BINDING_PATH=$work/src_binding_release_x86_64-unknown-linux-gnu.rs
bad=0; "$here/run.sh" "$out" "$work/target" jsc quickjs v8 || bad=1
lib=$(ldconfig -p | grep -o '/.*libjavascriptcoregtk-6.0.so.1$' | head -1)
{
    lscpu | grep 'Model name'
    dpkg-query -W -f '${Package} ${Version}, ${Installed-Size} KB installed\n' 'libjavascriptcoregtk-6.0-1' 'libicu*'
    ls -lL "$lib"
    for e in jsc quickjs v8; do echo "== $e needs"; ldd "$work/target/js-$e"; done
    echo "== the names of no header"; nm -D --defined-only "$lib" | grep -E 'JSContextGroupSetExecutionTimeLimit|JSGlobalContextSetUnhandledRejectionCallback|JSSynchronousGarbageCollectForDebugging|JSObjectGetTypedArrayBytesPtr'
} >"$out/machine.txt" 2>&1
cat "$out/machine.txt"
exit $bad
