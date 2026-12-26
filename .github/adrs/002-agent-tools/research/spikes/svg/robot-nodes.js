// A friendly robot on a hill at night. Click it and it waves.
stage.background = { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, "#070312"], [0.6, "#160a33"], [1, "#35125c"]] };

const lin = (a, b, x2 = 0, y2 = 1) => ({ type: "linear", x1: 0, y1: 0, x2, y2, stops: [[0, a], [1, b]] });

// stars: fixed places from a small generator, so that the sky is the same each time
let seed = 7;
const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
for (let i = 0; i < 90; i++) {
  const s = stage.add(circle({ x: rnd() * 1600, y: rnd() * 660, r: 1.2 + rnd() * rnd() * 3, fill: i % 7 ? "#f1eaff" : "#7fd4ff", alpha: 0.25 + rnd() * 0.65 }));
  if (i % 11 === 0) s.set({ glow: 14, animate: { alpha: { from: 1, to: 0.25, duration: 1400 + rnd() * 1800, repeat: true, yoyo: true } } });
}

// moon
stage.add(circle({ x: 1270, y: 210, r: 190, fill: { type: "radial", cx: 0.5, cy: 0.5, r: 0.5, stops: [[0, "#a870ff55"], [1, "#a870ff00"]] } }));
stage.add(circle({ x: 1270, y: 210, r: 96, fill: lin("#fbf8ff", "#c6b3ff", 1, 1), glow: { size: 46, color: "#b9a0ff", strength: 0.8 } }));
for (const [x, y, r] of [[1238, 180, 20], [1305, 232, 27], [1248, 258, 11], [1310, 162, 9]])
  stage.add(circle({ x, y, r, fill: "#a892e055" }));

// hills; they run on past the stage, for panes of another shape
stage.add(path({ d: "M-800 700 L0 720 C220 600 430 640 620 720 S1060 800 1260 690 S1520 640 1600 680 L2400 660 L2400 1900 L-800 1900 Z", fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 0.4, stops: [[0, "#2b1150"], [1, "#0f0820"]] } }));
const ridge = "M-800 930 C-500 930 -200 920 0 900 C260 860 460 760 800 760 S1320 870 1600 850 S2100 880 2400 870";
stage.add(path({ d: ridge + " L2400 1900 L-800 1900 Z", fill: { type: "linear", x1: 0, y1: 0, x2: 0, y2: 0.25, stops: [[0, "#1d0b3a"], [1, "#0a0514"]] } }));
stage.add(path({ d: ridge, stroke: "#a870ff", strokeWidth: 3, glow: { size: 18, color: "#a870ff", strength: 0.7 } }));

// robot, drawn round its middle at x 800
const shell = lin("#4a2b86", "#241047", 0.4, 1);
const edge = { stroke: "#a870ff", strokeWidth: 4 };
const robot = stage.add(group({ id: "robot", x: 800, y: 0 }));
robot.add(ellipse({ x: 0, y: 772, rx: 160, ry: 18, fill: "#05020b99" }));

// legs and feet
for (const s of [-1, 1]) {
  robot.add(rect({ x: s * 56 - 22, y: 665, width: 44, height: 84, radius: 16, fill: "#2c1656", ...edge }));
  robot.add(rect({ x: s * 62 - 48, y: 730, width: 96, height: 40, radius: 20, fill: shell, ...edge }));
}

// an arm hangs from its shoulder, so turning the group turns it there
function arm(side) {
  const g = group({ x: side * 122, y: 512, rotation: -side * 18 });
  g.add(rect({ x: -22, y: -6, width: 44, height: 138, radius: 22, fill: shell, ...edge }));
  g.add(circle({ x: 0, y: 150, r: 34, fill: shell, ...edge }));
  g.add(circle({ x: 0, y: 150, r: 12, fill: "#00b0ff", glow: 18 }));
  g.add(circle({ x: 0, y: 6, r: 27, fill: "#5a36a0", ...edge }));
  return robot.add(g);
}
const left = arm(-1), right = arm(1);

// body
robot.add(rect({ x: -122, y: 468, width: 244, height: 210, radius: 62, fill: shell, ...edge, glow: { size: 22, color: "#a870ff", strength: 0.6 } }));
robot.add(rect({ x: -76, y: 522, width: 152, height: 100, radius: 26, fill: "#0d0718", stroke: "#00b0ff", strokeWidth: 3 }));
robot.add(path({ d: "M0 596 C-34 574 -40 546 -19 543 C-8 542 -2 550 0 556 C2 550 8 542 19 543 C40 546 34 574 0 596 Z", fill: "#ff5e87", glow: 22 }));

// neck and head
robot.add(rect({ x: -34, y: 438, width: 68, height: 40, radius: 10, fill: "#2c1656", ...edge }));
for (const s of [-1, 1]) robot.add(rect({ x: s * 156 - 18, y: 310, width: 36, height: 76, radius: 16, fill: "#5a36a0", ...edge }));
robot.add(line({ x1: 0, y1: 262, x2: 0, y2: 204, stroke: "#a870ff", strokeWidth: 9 }));
robot.add(circle({ x: 0, y: 192, r: 20, fill: "#ff5e87", glow: { size: 44, color: "#ff5e87", strength: 1 }, animate: { alpha: { from: 1, to: 0.55, duration: 1100, repeat: true, yoyo: true } } }));
robot.add(rect({ x: -154, y: 248, width: 308, height: 196, radius: 76, fill: shell, ...edge, glow: { size: 26, color: "#a870ff", strength: 0.7 } }));
robot.add(rect({ x: -122, y: 280, width: 244, height: 134, radius: 52, fill: "#0b0517", stroke: "#00b0ff", strokeWidth: 3 }));
robot.add(path({ d: "M-112 318 Q-104 294 -74 291", stroke: "#f1eaff55", strokeWidth: 7 }));

const eyes = [-1, 1].map((s) => robot.add(group({ x: s * 56, y: 336 }, [
  ellipse({ x: 0, y: 0, rx: 25, ry: 29, fill: "#4fd0ff", glow: { size: 30, color: "#00b0ff", strength: 1 } }),
  circle({ x: 8, y: -10, r: 8, fill: "#ffffff" }),
])));
robot.add(path({ d: "M-34 383 Q0 407 34 383", stroke: "#4fd0ff", strokeWidth: 8, glow: 16 }));
for (const s of [-1, 1]) robot.add(ellipse({ x: s * 86, y: 385, rx: 17, ry: 9, fill: "#ff5e87aa", glow: 14 }));

const hint = stage.add(text({ x: 800, y: 918, text: "click the robot to say hello", fontSize: 34, fill: "#c9b8ff", align: "center" }));

async function blink() {
  await Promise.all(eyes.map((e) => e.to({ scale: [1, 0.08] }, 80)));
  await Promise.all(eyes.map((e) => e.to({ scale: [1, 1] }, 120)));
  setTimeout(blink, 2200 + Math.random() * 3000);
}
setTimeout(blink, 1500);

let waving = false;
robot.on("click", async () => {
  if (waving) return;
  waving = true;
  hint.text = "hello!";
  await right.to({ rotation: -140 }, 300, "ease-out");
  for (let i = 0; i < 3; i++) {
    await right.to({ rotation: -112 }, 230, "ease-in-out");
    await right.to({ rotation: -158 }, 230, "ease-in-out");
  }
  await right.to({ rotation: -18 }, 320, "ease-in-out");
  hint.text = "click the robot to say hello";
  waving = false;
});
