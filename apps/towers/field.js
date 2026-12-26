// One line that can be written in. The place of the cursor is counted in letters as a person sees them, so an emoji or an accent is one step.
let field = { text: "", at: 0 };
const LETTERS = 24, cut = new Intl.Segmenter(undefined, { granularity: "grapheme" });
const steps = s => [...cut.segment(s)].map(p => p.index).concat(s.length);
const backwards = s => /^[^\p{L}]*[\p{Script=Hebrew}\p{Script=Arabic}\p{Script=Syriac}\p{Script=Thaana}\p{Script=Nko}]/u.test(s);

// Gives back whether the key was one for the field.
function fieldKey(key) {
  const f = field, at = steps(f.text), before = Math.max(0, ...at.filter(n => n < f.at)), after = Math.min(f.text.length, ...at.filter(n => n > f.at));
  if (backwards(f.text)) key = { ArrowLeft: "ArrowRight", ArrowRight: "ArrowLeft" }[key] || key;
  if (key === "ArrowLeft") f.at = before;
  else if (key === "ArrowRight") f.at = after;
  else if (key === "Home") f.at = 0;
  else if (key === "End") f.at = f.text.length;
  else if (key === "Backspace") { f.text = f.text.slice(0, before) + f.text.slice(f.at); f.at = before; }
  else if (key === "Delete") f.text = f.text.slice(0, f.at) + f.text.slice(after);
  else {
    const typed = key === "Space" ? " " : /^[A-Z][A-Za-z]+$/.test(key) ? "" : plainWords(key), next = f.text.slice(0, f.at) + typed + f.text.slice(f.at);
    if (!typed) return false;
    // An accent or a skin colour joins the letter before it, so the whole is counted and not the key.
    if (steps(next).length - 1 > LETTERS) return true;
    f.text = next; f.at = steps(next).find(n => n >= f.at + typed.length);
  }
  drawField();
  return true;
}
let fieldAt = null;
function makeField(parent, x, y, w) {
  const size = 26 * k, h = 52 * k, pad = 14 * k;
  const box = parent.add(group({ id: "name", x, y, width: w, height: h, clip: true }));
  box.add(rect({ width: w, height: h, radius: 10 * k, fill: BOX, stroke: "#a870ff", strokeWidth: 3 }));
  const words = box.add(text({ id: "name-text", y: 9 * k, text: "", fontSize: size, fill: INK })), caret = box.add(rect({ id: "caret", y: 10 * k, width: 3 * k, height: 32 * k, fill: "#ff5e87" }));
  fieldAt = { words, caret, size, pad, w };
  box.on("click", e => {
    e.stop();
    const near = steps(field.text).map(n => [Math.abs(caretX(n) + words.x - (e.x - parent.x - x)), n]).sort((a, b) => a[0] - b[0]);
    field.at = near[0][1]; drawField();
  });
  drawField();
}
const caretX = n => { const { size } = fieldAt, part = textWidth(field.text.slice(0, n), size); return backwards(field.text) ? textWidth(field.text, size) - part : part; };
function drawField() {
  const { words, caret, pad, w } = fieldAt, x = caretX(field.at);
  // A long name slides, so that the cursor is always to be seen.
  const from = Math.min(pad, w - pad - 3 * k - x);
  to(words, { text: field.text, x: from }); to(caret, { x: from + x });
}
