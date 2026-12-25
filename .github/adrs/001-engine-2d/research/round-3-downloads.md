# Round 3: what a yes to the downloads would fetch

**The owner approved all four on 2026-12-25:** "ok yes download the 2d. ... if not i am approving now". Exactly this list, under `tmp` and nowhere else.

Worked out on 2026-12-25 from the package index of crates.io and the GitHub API alone. Nothing of it was fetched. Crates that are not listed are in the cargo cache of this Mac already. Everything goes under `tmp`, with the versions pinned.

## List 1: Skia, through `skia-safe` 0.159.0

- 15 crates from crates.io: cc 1.16.0, filetime 0.2.30, js-sys 0.3.108, skia-bindings 0.159.0, skia-safe 0.159.0, skia-svg-macros 0.2.1, tar 0.4.47, tokio 1.55.0, toml 1.2.3+spec-1.1.0, toml_datetime 1.1.3+spec-1.1.0, wasm-bindgen 0.2.131, wasm-bindgen-macro 0.2.131, wasm-bindgen-macro-support 0.2.131, wasm-bindgen-shared 0.2.131, web-sys 0.3.108. Some are for the web, and cargo may leave them out.
- One archive of 16,322,371 bytes (sha256 `368714e779d5d5d225126afb9740a72909449ce76b80696f84bde8cc843ccb78`, as GitHub states it) with Skia already built, which the build step of `skia-bindings` fetches from the releases of `github.com/rust-skia/skia-binaries`, tag `0.159.0`: `skia-binaries-3efd44b091e3bab76a56-aarch64-apple-darwin-ganesh-gl-jpegd-jpege-metal-pdf-svg-textlayout.tar.gz`. The people behind `rust-skia` built it, not Google. If the build step wants any other file, I stop and ask.

## List 2: `vello_cpu` 0.5.0

11 crates from crates.io: color 0.3.3, etagere 0.3.1, fearless_simd 1.4.0, fearless_simd_macros 0.1.0, glifo 0.6.0, guillotiere 0.7.0, kurbo 0.13.2, peniko 0.6.1, polycool 0.4.0, vello_common 0.5.0, vello_cpu 0.5.0.

## List 4: PixelGUI, found by the survey

From npm, MIT, by zenbu-labs, source at `github.com/zenbu-labs/terminal-browser` under `pixel`.

- `@zenbu-labs/pixel` 0.5.3 (0.6 MB unpacked) and `@zenbu-labs/pixel-native-darwin-arm64` 0.5.3 (19.3 MB unpacked, a built program).
- `react` 19.2.9, `react-reconciler` 0.33.0, and `scheduler` 0.27.0, which the reconciler needs. Fetched as archives and checked against the sums of the registry. npm itself does not run.
- The package has a script that runs after installing. It is installed with `--ignore-scripts`, and the script is read first. It runs only in a ph of our own.

## List 3: Blend2D

Source from GitHub, built here with the `cmake` and `clang++` that are installed. It has no release tags, so these are commits.

- `blend2d/blend2d` at `58ca9460b4138af6e793184682e9324e0a8053b2` (2026-09-05).
- `asmjit/asmjit` at `c5e044a02494a0f01c2399940b7cd50e59880d67` (2026-11-25), which it needs to be fast. If these two do not fit together, I say so and do not look for others.
