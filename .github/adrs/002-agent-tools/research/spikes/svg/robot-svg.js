load("svg.js");
stage.background = { type: "linear", x1: 0, y1: 0, x2: 0, y2: 1, stops: [[0, "#070310"], [0.65, "#150a2b"], [1, "#2a1250"]] };

// Stars by rule and not by chance, so that the sky is the same every time.
let small = "", big = "";
for (let i = 0; i < 110; i++) {
  const x = (i * 613 + 71) % 1580 + 10, y = (i * i * 137 + i * 59) % 690 + 15, r = i % 9 ? 1.6 : 3;
  const d = `M${x - r} ${y}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0z`;
  if (i % 9) small += d; else big += d;
}
stage.add(svg(`<svg>
  <defs>
    <radialGradient id="halo"><stop offset="0" stop-color="#a870ff" stop-opacity="0.45"/><stop offset="1" stop-color="#a870ff" stop-opacity="0"/></radialGradient>
    <linearGradient id="moon" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffffff"/><stop offset="1" stop-color="#c3adf5"/></linearGradient>
  </defs>
  <path d="${small}" fill="#8f7fc4"/>
  <path d="${big}" fill="#f1eaff" glow="10"/>
  <circle cx="1250" cy="230" r="240" fill="url(#halo)"/>
  <circle cx="1250" cy="230" r="100" fill="url(#moon)" glow="55"/>
  <circle cx="1215" cy="200" r="20" fill="#cbb9f3"/>
  <circle cx="1285" cy="255" r="28" fill="#cbb9f3"/>
  <circle cx="1275" cy="180" r="11" fill="#cbb9f3"/>
</svg>`));

stage.add(svg(`<svg>
  <defs>
    <linearGradient id="far" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2b1453"/><stop offset="1" stop-color="#160a2e"/></linearGradient>
    <linearGradient id="near" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a1a6e"/><stop offset="1" stop-color="#12072a"/></linearGradient>
  </defs>
  <path d="M-900 800 C-500 700 -200 850 0 790 C220 690 380 700 560 790 C820 920 1150 690 1600 760 C1900 800 2200 720 2500 770 L2500 1000 L-900 1000 Z" fill="url(#far)"/>
  <path d="M-900 945 C-500 940 -200 955 0 935 C300 900 520 815 800 815 C1080 815 1330 900 1600 925 C1900 950 2200 930 2500 940 L2500 1000 L-900 1000 Z" fill="url(#near)"/>
  <rect x="-900" y="999" width="3400" height="1600" fill="#12072a"/>
  <path d="M-900 945 C-500 940 -200 955 0 935 C300 900 520 815 800 815 C1080 815 1330 900 1600 925 C1900 950 2200 930 2500 940" fill="none" stroke="#a870ff" stroke-width="3" glow="18"/>
  <ellipse cx="800" cy="826" rx="160" ry="16" fill="#0a041866"/>
</svg>`));

stage.add(svg(`<svg>
  <defs>
    <linearGradient id="metal" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#d9c8ff"/><stop offset="0.5" stop-color="#a870ff"/><stop offset="1" stop-color="#6a3cc4"/></linearGradient>
    <linearGradient id="dark" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#140a29"/><stop offset="1" stop-color="#241046"/></linearGradient>
  </defs>
  <g id="robot">
    <rect x="718" y="716" width="54" height="92" rx="20" fill="#6a3cc4"/>
    <rect x="828" y="716" width="54" height="92" rx="20" fill="#6a3cc4"/>
    <rect x="690" y="788" width="100" height="40" rx="20" fill="url(#metal)"/>
    <rect x="810" y="788" width="100" height="40" rx="20" fill="url(#metal)"/>


    <rect x="772" y="465" width="56" height="50" rx="10" fill="#6a3cc4"/>
    <rect x="685" y="505" width="230" height="230" rx="62" fill="url(#metal)" glow="24"/>
    <rect x="730" y="555" width="140" height="110" rx="30" fill="url(#dark)"/>
    <path id="heart" d="M800 640 C770 620 757 604 762 590 C769 573 791 575 800 592 C809 575 831 573 838 590 C843 604 830 620 800 640 Z" fill="#ff5e87" glow="18"/>

    <g id="armL" transform-origin="660 556">
      <rect x="634" y="540" width="52" height="150" rx="26" fill="url(#metal)"/>
      <path d="M641 726 A29 29 0 1 1 679 726" fill="none" stroke="#d9c8ff" stroke-width="19"/>
    </g>
    <circle cx="660" cy="556" r="30" fill="#d9c8ff"/>
    <g id="armR" transform-origin="940 556">
      <rect x="914" y="540" width="52" height="150" rx="26" fill="url(#metal)"/>
      <path d="M921 726 A29 29 0 1 1 959 726" fill="none" stroke="#d9c8ff" stroke-width="19"/>
    </g>
    <circle cx="940" cy="556" r="30" fill="#d9c8ff"/>

    <rect x="793" y="220" width="14" height="70" rx="7" fill="#a870ff"/>
    <circle id="light" cx="800" cy="212" r="20" fill="#ff5e87" glow="36"/>
    <rect x="632" y="322" width="40" height="90" rx="18" fill="#6a3cc4"/>
    <rect x="928" y="322" width="40" height="90" rx="18" fill="#6a3cc4"/>
    <rect x="655" y="270" width="290" height="205" rx="78" fill="url(#metal)" glow="24"/>
    <rect x="683" y="300" width="234" height="145" rx="52" fill="url(#dark)"/>
    <g id="eyes" transform-origin="800 357">
      <circle cx="747" cy="357" r="27" fill="#00b0ff" glow="24"/>
      <circle cx="853" cy="357" r="27" fill="#00b0ff" glow="24"/>
      <circle cx="756" cy="348" r="8" fill="#f1eaff"/>
      <circle cx="862" cy="348" r="8" fill="#f1eaff"/>
    </g>
    <path id="mouth" d="M768 405 Q800 430 832 405" fill="none" stroke="#00b0ff" stroke-width="8" glow="12"/>
  </g>
</svg>`));
stage.add(svg(`<svg><text x="800" y="935" text-anchor="middle" font-size="30" fill="#c9b8f0">Click the robot to say hello</text></svg>`));

const eyes = find("eyes"), arm = find("armR"), light = find("light");
async function blink() {
  await eyes.to({ scale: [1, 0.08] }, 80);
  await eyes.to({ scale: [1, 1] }, 120);
  setTimeout(blink, 2000 + Math.random() * 3000);
}
setTimeout(blink, 1500);
setInterval(async () => { await light.to({ alpha: 0.35 }, 300); light.to({ alpha: 1 }, 500); }, 2400);

let waving = false;
find("robot").on("click", async () => {
  if (waving) return;
  waving = true;
  await arm.to({ rotation: -140 }, 300, "ease-out");
  for (let i = 0; i < 3; i++) {
    await arm.to({ rotation: -172 }, 220, "ease-in-out");
    await arm.to({ rotation: -130 }, 220, "ease-in-out");
  }
  await arm.to({ rotation: 0 }, 400, "ease-in-out");
  waving = false;
});
