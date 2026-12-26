// Three gauges that glide to a new value every two seconds.
stage.background = { type: "radial", cx: 0.5, cy: 0.45, r: 0.75, stops: [[0, "#1c0d38"], [1, "#0d0718"]] };

const AMBER = "#ffb020";
stage.add(text({ x: 800, y: 110, text: "System load", fontSize: 72, fontWeight: 700, fill: "#f1eaff", align: "center" }));
stage.add(text({ x: 800, y: 208, text: "a new reading every two seconds", fontSize: 32, fill: "#a99bcf", align: "center" }));

const gauges = [["Processor", "#a870ff", 42], ["Memory", "#00b0ff", 67], ["Disk", "#ff5e87", 86]].map(([name, color, first], i) => {
  const g = stage.add(group({ id: "g" + i, x: 290 + i * 510, y: 560 }));
  g.add(rect({ x: -230, y: -250, width: 460, height: 560, radius: 40, fill: "#160b2c", stroke: "#a870ff33", strokeWidth: 2 }));
  // ticks as one path
  let d = "";
  for (let k = 0; k <= 20; k++) {
    const a = (135 + k * 13.5) * Math.PI / 180, r = k % 5 ? 132 : 124;
    d += "M" + (Math.cos(a) * r).toFixed(1) + " " + (Math.sin(a) * r).toFixed(1) + "L" + (Math.cos(a) * 142).toFixed(1) + " " + (Math.sin(a) * 142).toFixed(1);
  }
  g.add(path({ d, stroke: "#a99bcf66", strokeWidth: 3 }));
  g.add(arc({ x: 0, y: 0, r: 176, start: 135, end: 405, stroke: "#2d1a52", strokeWidth: 34 }));
  const ring = g.add(arc({ x: 0, y: 0, r: 176, start: 135, end: 135, strokeWidth: 34 }));
  const tip = g.add(circle({ x: 0, y: 0, r: 9, fill: "#ffffff" }));
  const number = g.add(text({ x: 0, y: -74, text: "", fontSize: 110, fontWeight: 800, fill: "#f1eaff", align: "center" }));
  g.add(text({ x: 0, y: 66, text: "percent", fontSize: 30, fill: "#a99bcf", align: "center" }));
  g.add(text({ x: 0, y: 214, text: name, fontSize: 48, fontWeight: 600, fill: "#f1eaff", align: "center" }));

  const gauge = { value: 0, stop: null };
  function show(v) {
    gauge.value = v;
    const hot = Math.round(v) >= 80, c = hot ? AMBER : color;
    const end = 135 + 2.7 * v, a = end * Math.PI / 180;
    ring.set({ end, stroke: c, glow: { size: 30, color: c, strength: 0.9 } });
    tip.set({ x: Math.cos(a) * 176, y: Math.sin(a) * 176, glow: { size: 24, color: c, strength: 1 } });
    number.set({ text: String(Math.round(v)), fill: hot ? AMBER : "#f1eaff" });
  }
  gauge.glide = (to) => {
    if (gauge.stop) gauge.stop();
    const from = gauge.value;
    let time = 0;
    gauge.stop = onFrame((t, dt) => {
      time = Math.min(1, time + Math.min(dt, 0.05) / 0.8);
      show(from + (to - from) * (1 - Math.pow(1 - time, 3)));
      if (time === 1) { gauge.stop(); gauge.stop = null; }
    });
  };
  show(first);
  return gauge;
});

setInterval(() => gauges.forEach((g) => g.glide(8 + Math.floor(Math.random() * 90))), 2000);
