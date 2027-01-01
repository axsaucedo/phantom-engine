# The lighthouse keeper's handbook

A made-up page for trying renderers. It has **bold words**, `code in a line`, and a paragraph that is long enough to be broken into several lines at any width that a pane is likely to have.

## Lamps and their hours

| Lamp | Colour | Hours | Oil left |
|---|---|---|---|
| North tower | white | 1,204 | 82% |
| Harbour wall | green | 311 | 47% |
| Old pier | red | 2,950 | 9% |

- Trim the wick before dusk, and never after
- Note the wind, the tide and the ships that pass
- Ring the bell 3 times when the fog comes in

## The bell, in code

```rust
/// How often the bell rings in a fog.
fn rings(fog: f32, ships: usize) -> usize {
    let base = if fog > 0.5 { 3 } else { 1 };
    base + ships.min(4) // never more than 7
}
```

## The same greeting in several scripts

Latin: Good evening, the lamp is lit. fi fl ffi, naïve café, Łódź, Ærøskøbing.

Greek and Cyrillic: Καλησπέρα, το φως άναψε. Добрый вечер, лампа горит.

مساء الخير، المصباح مضاء والبحر هادئ هذه الليلة.

晚上好，灯已经点亮，今晚海面很平静。船只可以安全进港。

こんばんは、灯台の明かりがつきました。

Emoji: 🌊 🚢 🔔 👩‍🚀 🇳🇴 👍🏽

### What to do at dawn

Put out the lamp, clean the glass and write down the hours. Then sleep, because the next night is as long as this one, and the sea doesn't wait for a keeper who is tired.

- Count the gulls
- Oil the hinge of the door
- Send the log to the harbour
