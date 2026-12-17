"""Draw the FluxCopy app icon (no dependencies) and write icon.png + icon.ico.

Usage: python -I scripts/make_icon.py gui/icons
Design: rounded square, blue-to-violet gradient, two white forward chevrons.
"""
import math
import struct
import sys
import zlib
from pathlib import Path

SIZE = 256
SS = 4  # supersampling per axis


def inside_rounded(x, y, r=56, pad=8):
    lo, hi = pad, SIZE - pad
    if not (lo <= x <= hi and lo <= y <= hi):
        return False
    cx = min(max(x, lo + r), hi - r)
    cy = min(max(y, lo + r), hi - r)
    return (x - cx) ** 2 + (y - cy) ** 2 <= r * r


def dist_to_segment(px, py, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay
    t = max(0.0, min(1.0, ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)))
    return math.hypot(px - (ax + t * dx), py - (ay + t * dy))


def in_chevron(x, y, ox, width=22):
    # ">" made of two thick strokes meeting at the tip.
    tip = (ox + 52, 128)
    top = (ox, 72)
    bot = (ox, 184)
    return min(
        dist_to_segment(x, y, *top, *tip),
        dist_to_segment(x, y, *bot, *tip),
    ) <= width / 2


def pixel(x, y):
    if not inside_rounded(x, y):
        return (0, 0, 0, 0)
    if in_chevron(x, y, 62) or in_chevron(x, y, 122):
        return (255, 255, 255, 255)
    t = (x + y) / (2 * SIZE)
    a, b = (37, 99, 235), (124, 58, 237)  # blue-600 -> violet-600
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)


def render():
    rows = []
    for y in range(SIZE):
        row = bytearray([0])  # PNG filter: none
        for x in range(SIZE):
            acc = [0, 0, 0, 0]
            for sy in range(SS):
                for sx in range(SS):
                    p = pixel(x + (sx + 0.5) / SS, y + (sy + 0.5) / SS)
                    for i in range(4):
                        acc[i] += p[i] * (p[3] if i < 3 else 1)
            alpha = acc[3] / (SS * SS)
            if alpha:
                rgb = [round(acc[i] / acc[3]) for i in range(3)]
            else:
                rgb = [0, 0, 0]
            row += bytes(rgb + [round(alpha)])
        rows.append(bytes(row))
    return b"".join(rows)


def png(raw):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    ihdr = struct.pack(">IIBBBBB", SIZE, SIZE, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def ico(png_bytes):
    header = struct.pack("<HHH", 0, 1, 1)
    entry = struct.pack("<BBBBHHII", 0, 0, 0, 0, 1, 32, len(png_bytes), 6 + 16)
    return header + entry + png_bytes


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    data = png(render())
    (out / "icon.png").write_bytes(data)
    (out / "icon.ico").write_bytes(ico(data))
    print("wrote", out / "icon.png", out / "icon.ico")


if __name__ == "__main__":
    main()
