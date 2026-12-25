"""Raw RGBA pixels to a PNG, to look at a shot: python3 png.py IN WIDTH HEIGHT OUT"""
import struct, sys, zlib

raw, w, h, out = open(sys.argv[1], "rb").read(), int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
rows = b"".join(b"\0" + raw[y * w * 4 : (y + 1) * w * 4] for y in range(h))
part = lambda name, d: struct.pack(">I", len(d)) + name + d + struct.pack(">I", zlib.crc32(name + d))
open(out, "wb").write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 1)) + part(b"IEND", b""))
