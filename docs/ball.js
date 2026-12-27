// A ball falls and bounces. A click throws it up and counts, and it follows the hand.
const ball = stage.add(circle({ id: "ball", x: stage.width / 2, y: 200, r: 60, fill: "#ff5e87", glow: 40, draggable: true }));
const label = stage.add(text({ x: stage.width / 2, y: 40, text: "0 hits", fontSize: 40, align: "center" }));
let speed = 0, hits = 0;
onFrame((t, dt) => {
  if (pointer.down) return;
  speed += 1800 * dt; ball.y += speed * dt;
  const floor = stage.height - 100;
  if (ball.y > floor) { ball.y = floor; speed *= -0.8; }
});
ball.on("click", async () => {
  speed = -900; label.text = ++hits + " hits";
  await ball.to({ scale: 1.4 }, 100);
  ball.to({ scale: 1 }, 500, "elastic");
});
