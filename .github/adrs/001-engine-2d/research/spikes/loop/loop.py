"""loop.c in Python. numpy works out the pixels; the dots are small stamps, in numpy or, with 'pillow', circles without soft edges from Pillow."""
import mmap, os, sys, time
import numpy as np

W, H, n, pillow = 2352, 1518, int(sys.argv[1]), "pillow" in sys.argv
f = os.open(sys.argv[2], os.O_RDWR | os.O_CREAT, 0o644)
os.ftruncate(f, W * H * 4)
p = np.frombuffer(mmap.mmap(f, W * H * 4), np.uint8).reshape(H, W, 4)
if pillow:
    from PIL import Image, ImageDraw
    image = Image.frombuffer("RGBA", (W, H), p, "raw", "RGBA", 0, 1)
    image.readonly = 0
    pen = ImageDraw.Draw(image, "RGBA")
colours = np.array([[0, 176, 255], [255, 94, 135], [168, 112, 255]], np.float32)
where = np.arange(H, dtype=np.float32)[:, None] + np.arange(W, dtype=np.float32)
low, high = np.array([13, 7, 24], np.float32), np.array([90, 40, 160], np.float32)
p[..., 3] = 255
j = np.arange(1000)


def frame(i):
    v = (where + 8 * i) / 900
    v = np.abs(2 * (v - np.trunc(v)) - 1)
    for c in range(3):
        p[..., c] = low[c] + (high[c] - low[c]) * v
    xs, ys = j * 37 % W + 40 * np.sin(i / 20 + j), j * 91 % H + 40 * np.cos(i / 25 + j)
    for k, (x, y) in enumerate(zip(xs.tolist(), ys.tolist())):
        if pillow:
            pen.ellipse((x - 6, y - 6, x + 6, y + 6), fill=(*map(int, colours[k % 3]), 204))
            continue
        x0, x1, y0, y1 = int(max(0, x - 7)), max(0, min(W, int(np.ceil(x + 8)))), int(max(0, y - 7)), max(0, min(H, int(np.ceil(y + 8))))
        v, u = np.ogrid[y0:y1, x0:x1]
        a = np.clip(6.5 - np.sqrt((u - x) ** 2 + (v - y) ** 2), 0, 1)[..., None] * 0.8
        q = p[y0:y1, x0:x1, :3]
        q[:] = q + (colours[k % 3] - q) * a


if n == 0:
    sys.exit(frame(0))
ms, c = [], time.process_time()
for i in range(n):
    t = time.perf_counter()
    frame(i)
    ms.append((time.perf_counter() - t) * 1e3)
c = (time.process_time() - c) * 1e3 / n
ms.sort()
print('{"ms":%.2f,"p95":%.2f,"cpu":%.2f}' % (ms[n // 2], ms[n * 95 // 100], c))
