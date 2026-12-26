// The same dots moved in Rust, inside the engine.
const HEX = args[0], N = Number(args[1] ?? 5000);
const bytes = Uint8Array.from(HEX.match(/../g).map(h => parseInt(h, 16)));
const rust = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports, at = new Float64Array(rust.memory.buffer, rust.place(), 2 * N);
const dots = []; for (let i = 0; i < N; i++) { at[2 * i] = 800 + Math.cos(i) * i / N * 700; at[2 * i + 1] = 500 + Math.sin(i) * i / N * 400; dots.push(stage.add(circle({ x: at[2 * i], y: at[2 * i + 1], r: 4, fill: "#a870ff" }))); }
stage.fps = 60;
onFrame((t, dt) => { rust.step(N, dt); for (let i = 0; i < N; i++) { dots[i].x = at[2 * i]; dots[i].y = at[2 * i + 1]; } });
