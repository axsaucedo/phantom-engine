"""Fetches the free fonts from their official repositories at fixed commits, checks each by its git sum, and writes fonts.json. fetch.py FOLDER"""
import hashlib, json, os, sys, urllib.parse, urllib.request

GOOGLE = "https://raw.githubusercontent.com/google/fonts/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/"
EMOJI = "https://raw.githubusercontent.com/googlefonts/noto-emoji/3f09871afd5de7289104b2feb6192f5c196af32a/2D/fonts/"
# name, role, from, git blob sum
FONTS = [
    ("Inter.ttf", "text", GOOGLE + "inter/Inter[opsz,wght].ttf", "047c92f6e2212473dc436020afed689527076d44"),
    ("Inter-Italic.ttf", "text-italic", GOOGLE + "inter/Inter-Italic[opsz,wght].ttf", "c177578428248f08eedcc60e292acc6f414c2167"),
    ("JetBrainsMono.ttf", "code", GOOGLE + "jetbrainsmono/JetBrainsMono[wght].ttf", "aa310be8b717fe3774f9444dd89d5f4101cc6d10"),
    ("JetBrainsMono-Italic.ttf", "code-italic", GOOGLE + "jetbrainsmono/JetBrainsMono-Italic[wght].ttf", "5210f7350c95eef62d53de85b5953f4d5ff022ec"),
    ("NotoSansArabic.ttf", "arabic", GOOGLE + "notosansarabic/NotoSansArabic[wdth,wght].ttf", "f1d01edce4ebaedcbe9a06fc75fec07b304ec3df"),
    ("NotoSansSC.ttf", "chinese", GOOGLE + "notosanssc/NotoSansSC[wght].ttf", "fb0637bafbcd804fe32152370a1225990745b4bc"),
    ("Noto-COLRv1.ttf", "emoji", EMOJI + "Noto-COLRv1.ttf", "d1c82373d26e6949d81bbaefa4323f1e19f77262"),
    ("NotoColorEmoji.ttf", "emoji-bitmap", EMOJI + "NotoColorEmoji.ttf", "e605743d05f261634f0b3f68a439d9b557d8f335"),
    ("Nunito.ttf", "text-rounded", GOOGLE + "nunito/Nunito[wght].ttf", "2ec1f4b0676c83ef33049db87b311171699e9192"),
]
out = os.path.abspath(sys.argv[1])
os.makedirs(out, exist_ok=True)
told = []
for name, role, url, sum in FONTS:
    path = f"{out}/{name}"
    if not os.path.exists(path):
        with urllib.request.urlopen(urllib.parse.quote(url, safe=":/")) as r: data = r.read()
        got = hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()
        assert sum == got, f"{name}: expected {sum}, got {got}"
        open(path, "wb").write(data)
    data = open(path, "rb").read()
    told.append({"role": role, "file": name, "path": path, "size": len(data)})
    print(role, name, len(data), hashlib.sha256(data).hexdigest(), url)
json.dump(told, open(f"{out}/fonts.json", "w"), indent=1)
