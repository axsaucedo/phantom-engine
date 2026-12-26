// The same panel as an application does it: what there is, in what order. The size of the pane goes into the layout, and a letter is always as large.
load("ui.js");
ui.app(ui.row([
  ui.space(),
  ui.panel([
    ui.field({ label: "Name", value: "Payment service" }), ui.label("Shape", { dim: true }),
    ui.row(["Box", "Round", "Note"].map((s, i) => ui.button(s, { grow: 1, chosen: !i }))), ui.label("Arrows", { dim: true }),
    ui.list({ at: 0, items: ["to Orders", "to Ledger", "from Shop", "from Tests", "to Mail"] }),
  ], { title: "Box", width: 460 }),
], { pad: 20 }));
