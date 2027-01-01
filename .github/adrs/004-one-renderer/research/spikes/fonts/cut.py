"""Cuts the fonts of fetch.py down and prints their sizes, as they are and packed by xz. Needs fontTools. cut.py FOLDER, writes FOLDER/cut/"""
import lzma, os, sys
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

dir = sys.argv[1]
os.makedirs(f"{dir}/cut", exist_ok=True)
run = lambda *r: {c for a, b in r for c in range(a, b + 1)}
# Latin with all accents, Greek, Cyrillic, punctuation, currency, arrows, mathematics, boxes, shapes, marks.
WEST = run((0x20, 0x52F), (0x1E00, 0x1FFF), (0x2000, 0x2BFF), (0xA720, 0xA7FF), (0xFB00, 0xFB06), (0xFFFD, 0xFFFD))
# The 6763 signs of GB 2312, which cover almost all of everyday simplified Chinese, and the marks between them.
GB = {ord(bytes([a, b]).decode("gb2312", "ignore") or " ") for a in range(0xB0, 0xF8) for b in range(0xA1, 0xFF)}
# And the Japanese syllables.
HAN = GB | run((0x3000, 0x30FF), (0xFF00, 0xFFEF))

def cut(name, to, signs=None, pin=None):
    f = TTFont(f"{dir}/{name}")
    if pin: f = instantiateVariableFont(f, pin)
    o = Options(layout_features=["*"], hinting=False, name_IDs=["*"], notdef_outline=True, glyph_names=False)
    if signs is not None:
        s = Subsetter(o); s.populate(unicodes=signs); s.subset(f)
    f.save(f"{dir}/cut/{to}")
    told(f"cut/{to}")

def told(path):
    b = open(f"{dir}/{path}", "rb").read()
    f = TTFont(f"{dir}/{path}")
    print(f"{path:34} {len(b)/1e6:7.2f} MB {len(lzma.compress(b, preset=9))/1e6:7.2f} MB xz {len(f.getBestCmap()):6} signs {f['maxp'].numGlyphs:6} glyphs  {','.join(a.axisTag for a in f['fvar'].axes) if 'fvar' in f else '-'}", flush=True)

for n in sorted(os.listdir(dir)):
    if n.endswith(".ttf"): told(n)
cut("Inter.ttf", "Inter.ttf", WEST)
cut("Inter-Italic.ttf", "Inter-Italic.ttf", WEST)
cut("JetBrainsMono.ttf", "JetBrainsMono.ttf", WEST)
cut("JetBrainsMono-Italic.ttf", "JetBrainsMono-Italic.ttf", WEST)
cut("NotoSansArabic.ttf", "NotoSansArabic.ttf", None, {"wdth": 100})
cut("NotoSansSC.ttf", "NotoSansSC.ttf", HAN)
cut("NotoSansSC.ttf", "NotoSansSC-400.ttf", HAN, {"wght": 400})
cut("NotoSansSC.ttf", "NotoSansSC-all-400.ttf", None, {"wght": 400})

# Whether the page of scene A has all its letters in the cut fonts.
page = {ord(c) for c in open(os.path.dirname(os.path.abspath(__file__)) + "/../scenes/a.md").read() if c > " "}
for n in ("cut/Inter.ttf", "cut/JetBrainsMono.ttf", "cut/NotoSansArabic.ttf", "cut/NotoSansSC.ttf", "Noto-COLRv1.ttf"):
    has = set(TTFont(f"{dir}/{n}").getBestCmap()); print(f"{n} has {len(page & has)} of what is left"); page -= has
print("nobody has", [hex(c) for c in page])
