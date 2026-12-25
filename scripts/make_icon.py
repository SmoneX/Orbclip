"""Regenerate the Orbclip app icon to match the frosted pale-blue / blue-scissors
design language. Pure stdlib (zlib + struct), no third-party assets, no licence
risk. Run: python scripts/make_icon.py
"""
import math
import os
import struct
import zlib

OUT = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                   "src-tauri", "icons")
os.makedirs(OUT, exist_ok=True)

BLUE = (43, 124, 246)


def sd_round_rect(u, v, half, rad):
    qx = abs(u - 0.5) - (half - rad)
    qy = abs(v - 0.5) - (half - rad)
    return math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - rad


def dist_segment(px, py, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def blend(bg, fg, a):
    return tuple(int(bg[i] * (1 - a) + fg[i] * a) for i in range(3))


def render(size):
    raw = bytearray()
    half, rad = 0.47, 0.13
    blade = max(0.018, 1.6 / size)
    ring = max(0.020, 1.8 / size)
    for y in range(size):
        raw.append(0)  # PNG filter byte
        for x in range(size):
            u, v = (x + 0.5) / size, (y + 0.5) / size
            d = sd_round_rect(u, v, half, rad)
            if d > 0:
                raw.extend(b"\x00\x00\x00\x00")
                continue

            # pale-blue diagonal gradient
            t = min(1.0, max(0.0, (u * 0.55 + v * 0.45)))
            r = int(244 - 78 * t)
            g = int(251 - 42 * t)
            b = int(255 - 12 * t)
            col = (r, g, b)

            # top-left specular sheen
            sheen = max(0.0, 1.0 - math.hypot(u - 0.30, v - 0.22) / 0.55) ** 2
            col = blend(col, (255, 255, 255), 0.55 * sheen)

            # white inner border
            edge = -d
            if edge < 2.0 / size:
                col = blend(col, (255, 255, 255), 0.85)

            # blue scissors: two blades crossing at the centre, two finger rings
            d1 = dist_segment(u, v, 0.40, 0.62, 0.66, 0.27)
            d2 = dist_segment(u, v, 0.60, 0.62, 0.34, 0.27)
            r1 = abs(math.hypot(u - 0.355, v - 0.705) - 0.085)
            r2 = abs(math.hypot(u - 0.645, v - 0.705) - 0.085)
            pivot = math.hypot(u - 0.5, v - 0.49) - 0.022

            ink = min(d1, d2) - blade
            ink = min(ink, r1 - ring, r2 - ring, pivot)
            if ink <= 0:
                aa = min(1.0, max(0.0, -ink * size / 1.4))
                col = blend(col, BLUE, aa)

            a = 255
            if d > -1.0 / size:
                a = int(255 * min(1.0, -d * size + 1.0))
            raw.extend((col[0], col[1], col[2], a))
    return bytes(raw)


def chunk(t, data):
    return (struct.pack(">I", len(data)) + t + data +
            struct.pack(">I", zlib.crc32(t + data) & 0xFFFFFFFF))


def png(size, raw):
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) +
            chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


for s, name in ((32, "32x32.png"), (128, "128x128.png"), (256, "128x128@2x.png")):
    data = png(s, render(s))
    with open(os.path.join(OUT, name), "wb") as f:
        f.write(data)
    if s == 256:
        with open(os.path.join(OUT, "icon.png"), "wb") as f:
            f.write(data)
        entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(data), 22)
        with open(os.path.join(OUT, "icon.ico"), "wb") as f:
            f.write(struct.pack("<HHH", 0, 1, 1) + entry + data)

print("icons generated:", sorted(os.listdir(OUT)))
