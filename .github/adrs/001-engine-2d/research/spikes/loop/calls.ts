const C = Deno.dlopen(Deno.args[0], {add: {parameters: ["f64", "f64"], result: "f64"}}), add = C.symbols.add, n = 1e7
let s = 0
for (let i = 0; i < 1e5; i++) s = add(s, i)
const t = performance.now()
for (let i = 0; i < n; i++) s = add(s, i)
console.log("Deno ffi", (performance.now() - t) / n * 1e6 + " ns")
