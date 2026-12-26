// The side panel of an editor on a stage of 1600 by 1000, as a game does it: every place is a number, and the engine scales all of it to the pane.
const INK = "#f1eaff", DIM = "#a99bc9", MAIN = "#a870ff", X = 1120, W = 460;
stage.background = "#0d0718";
stage.add(rect({ x: 20, y: 20, width: 1080, height: 960, radius: 12, fill: "#120921", stroke: "#33254f", strokeWidth: 1.5 }));
stage.add(rect({ x: X, y: 20, width: W, height: 960, radius: 12, fill: "#180d2b", stroke: "#33254f", strokeWidth: 1.5 }));
const words = (x, y, s, fill = INK, more) => stage.add(text({ x, y, text: s, fontSize: 24, fill, ...more }));
words(X + 20, 36, "Box", INK, { fontWeight: 650 });
words(X + 20, 86, "Name", DIM);
stage.add(rect({ x: X + 20, y: 120, width: W - 40, height: 46, radius: 10, fill: "#0d0718", stroke: "#4a3272", strokeWidth: 1.5 }));
words(X + 34, 127, "Payment service");
words(X + 20, 186, "Shape", DIM);
["Box", "Round", "Note"].forEach((s, i) => { const w = (W - 40 - 24) / 3, x = X + 20 + i * (w + 12); stage.add(rect({ x, y: 220, width: w, height: 46, radius: 10, fill: i ? "#180d2b" : "#46307a", stroke: i ? "#4a3272" : MAIN, strokeWidth: 1.5 })); words(x + w / 2, 227, s, INK, { align: "center" }); });
words(X + 20, 286, "Arrows", DIM);
["to Orders", "to Ledger", "from Shop", "from Tests", "to Mail"].forEach((s, i) => { stage.add(rect({ x: X + 20, y: 320 + i * 40, width: W - 40, height: 38, radius: 6, fill: i ? "#120921" : "#33254f" })); words(X + 32, 323 + i * 40, s); });
