#!/usr/bin/env python3
"""Compare a harness render against the design mockup, region by region (stdlib only).

Usage: python3 scripts/ui_compare.py MOCKUP.png RENDER.png [OUT_DIR]

The mockup PNG includes a drop shadow and frame; the app window starts at WINDOW_ORIGIN.
Prints the mean absolute per-channel difference (0-255) per layout region and writes
`<region>-compare.png` (mockup crop above render crop) into OUT_DIR for inspection.
"""
import struct
import sys
import zlib
from pathlib import Path

WINDOW_ORIGIN = (28, 22)
WINDOW_SIZE = (1369, 1095)
# (name, x0, y0, x1, y1) in window coordinates.
REGIONS = [
    ("sidebar", 0, 0, 272, 1095),
    ("header", 274, 0, 1369, 145),
    ("stat-cards", 274, 145, 1369, 312),
    ("middle-cards", 274, 312, 1369, 664),
    ("console", 274, 664, 1369, 830),
    ("below", 274, 830, 1369, 1095),
]


def load_png(path):
    data = Path(path).read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a PNG"
    pos, idat = 8, b""
    while pos < len(data):
        (length,) = struct.unpack(">I", data[pos : pos + 4])
        kind, chunk = data[pos + 4 : pos + 8], data[pos + 8 : pos + 8 + length]
        if kind == b"IHDR":
            width, height, depth, color = struct.unpack(">IIBB", chunk[:10])
            assert depth == 8 and color in (2, 6), f"{path}: unsupported PNG format"
        elif kind == b"IDAT":
            idat += chunk
        pos += 12 + length
    bpp = 3 if color == 2 else 4
    raw, stride = zlib.decompress(idat), width * bpp
    rows, prev, p = [], bytearray(stride), 0
    for _ in range(height):
        filt, line = raw[p], bytearray(raw[p + 1 : p + 1 + stride])
        p += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0
            b, c = prev[x], (prev[x - bpp] if x >= bpp else 0)
            if filt == 1:
                line[x] = (line[x] + a) & 255
            elif filt == 2:
                line[x] = (line[x] + b) & 255
            elif filt == 3:
                line[x] = (line[x] + (a + b) // 2) & 255
            elif filt == 4:
                pa, pb, pc = abs(b - c), abs(a - c), abs(a + b - 2 * c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line[i] for i in range(stride) if i % bpp < 3))  # keep RGB
        prev = line
    return width, height, rows


def save_png(path, width, rows):
    raw = b"".join(b"\x00" + r for r in rows)
    def chunk(kind, body):
        return struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    ihdr = struct.pack(">IIBBBBB", width, len(rows), 8, 2, 0, 0, 0)
    Path(path).write_bytes(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(raw, 6)) + chunk(b"IEND", b""))


def main():
    mockup_path, render_path = sys.argv[1], sys.argv[2]
    out_dir = Path(sys.argv[3] if len(sys.argv) > 3 else Path(render_path).parent / "compare")
    out_dir.mkdir(parents=True, exist_ok=True)
    _, _, mock_rows = load_png(mockup_path)
    rw, rh, render_rows = load_png(render_path)
    assert (rw, rh) == WINDOW_SIZE, f"render is {rw}x{rh}, expected {WINDOW_SIZE}"
    ox, oy = WINDOW_ORIGIN
    mock = [r[ox * 3 : (ox + WINDOW_SIZE[0]) * 3] for r in mock_rows[oy : oy + WINDOW_SIZE[1]]]
    total = 0
    for name, x0, y0, x1, y1 in REGIONS:
        diff = n = 0
        for y in range(y0, y1):
            a, b = mock[y][x0 * 3 : x1 * 3], render_rows[y][x0 * 3 : x1 * 3]
            diff += sum(abs(p - q) for p, q in zip(a, b))
            n += len(a)
        score = diff / n
        total += diff
        save_png(out_dir / f"{name}-compare.png", x1 - x0,
                 [m[x0 * 3 : x1 * 3] for m in mock[y0:y1]] + [b"\x00" * ((x1 - x0) * 3)] * 4
                 + [r[x0 * 3 : x1 * 3] for r in render_rows[y0:y1]])
        print(f"{name:14s} mean diff {score:6.2f}")
    print(f"{'overall':14s} mean diff {total / (WINDOW_SIZE[0] * WINDOW_SIZE[1] * 3):6.2f}")
    print(f"crops: {out_dir}")


if __name__ == "__main__":
    main()
