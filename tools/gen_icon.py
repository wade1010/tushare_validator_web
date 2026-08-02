#!/usr/bin/env python
# 生成 Tushare 中转站验证工具的图标
#  - resources/app.ico  多尺寸(16/32/48/64/128/256) PNG-in-ICO，用于嵌入 exe + 窗口图标资源
#  - src/app.png        256x256 单张 PNG，用于运行时设置窗口图标(include_bytes!)
#  - src/favicon.b64    网页 favicon 的 base64 data URI 片段
import struct, zlib, math, os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

def draw_logo(S):
    """画一个圆角方块渐变背景 + 白色对勾的图标，外部透明。返回 RGBA 原始字节(每行带 filter=0)。"""
    buf = [[(0, 0, 0, 0) for _ in range(S)] for _ in range(S)]

    def setpx(x, y, r, g, b, a):
        if 0 <= x < S and 0 <= y < S:
            buf[y][x] = (r, g, b, a)

    # 圆角矩形背景(垂直渐变)
    r = int(round(S * 0.20))
    c_top = (41, 121, 255)   # #2979ff 顶部亮蓝
    c_bot = (13, 71, 161)    # #0d47a1 底部深蓝
    for y in range(S):
        for x in range(S):
            cx = cy = None
            if x < r and y < r:
                cx, cy = r, r
            elif x > S - 1 - r and y < r:
                cx, cy = S - 1 - r, r
            elif x < r and y > S - 1 - r:
                cx, cy = r, S - 1 - r
            elif x > S - 1 - r and y > S - 1 - r:
                cx, cy = S - 1 - r, S - 1 - r
            if cx is not None and (x - cx) ** 2 + (y - cy) ** 2 > r * r:
                continue
            t = y / (S - 1)
            rr = int(c_top[0] + (c_bot[0] - c_top[0]) * t)
            gg = int(c_top[1] + (c_bot[1] - c_top[1]) * t)
            bb = int(c_top[2] + (c_bot[2] - c_top[2]) * t)
            setpx(x, y, rr, gg, bb, 255)

    # 白色对勾(两段线段 + 圆角端帽)
    lw = max(2, S * 0.085)

    def dist_seg(px, py, ax, ay, bx, by):
        dx, dy = bx - ax, by - ay
        if dx == 0 and dy == 0:
            return math.hypot(px - ax, py - ay)
        t = ((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)
        t = max(0.0, min(1.0, t))
        return math.hypot(px - (ax + t * dx), py - (ay + t * dy))

    A = (S * 0.28, S * 0.53)
    B = (S * 0.45, S * 0.70)
    C = (S * 0.74, S * 0.34)
    for y in range(S):
        for x in range(S):
            d = min(dist_seg(x, y, *A, *B), dist_seg(x, y, *B, *C))
            if d <= lw / 2:
                setpx(x, y, 255, 255, 255, 255)
            elif d <= lw / 2 + 1:  # 轻微抗锯齿边缘
                a0 = buf[y][x][3]
                setpx(x, y, 255, 255, 255, max(120, a0))

    raw = bytearray()
    for y in range(S):
        raw.append(0)  # PNG filter byte
        for x in range(S):
            rr, gg, bb, aa = buf[y][x]
            raw += bytes((rr, gg, bb, aa))
    return bytes(raw)


def png_encode(raw, S):
    def chunk(typ, data):
        c = typ + data
        return struct.pack(">I", len(data)) + c + struct.pack(">I", zlib.crc32(c) & 0xFFFFFFFF)

    sig = b"\x89PNG\r\n\x1a\n"
    ihdr = struct.pack(">IIBBBBB", S, S, 8, 6, 0, 0, 0)  # 8-bit RGBA
    comp = zlib.compress(raw, 9)
    return sig + chunk(b"IHDR", ihdr) + chunk(b"IDAT", comp) + chunk(b"IEND", b"")


def ico_from_pngs(pngs):
    count = len(pngs)
    icondir = struct.pack("<HHH", 0, 1, count)
    offset = 6 + count * 16
    entries = bytearray()
    data = bytearray()
    for (S, png) in pngs:
        w = S if S < 256 else 0
        entries += struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(png), offset)
        data += png
        offset += len(png)
    return icondir + entries + data


def main():
    sizes = [16, 32, 48, 64, 128, 256]
    pngs = []
    for s in sizes:
        raw = draw_logo(s)
        pngs.append((s, png_encode(raw, s)))

    ico_path = os.path.join(ROOT, "resources", "app.ico")
    with open(ico_path, "wb") as f:
        f.write(ico_from_pngs(pngs))
    print("wrote", ico_path, os.path.getsize(ico_path), "bytes")

    # 256 单张 PNG 给运行时窗口图标
    png256 = pngs[-1][1]
    png_path = os.path.join(ROOT, "src", "app.png")
    with open(png_path, "wb") as f:
        f.write(png256)
    print("wrote", png_path)

    # favicon base64
    b64 = __import__("base64").b64encode(png256).decode("ascii")
    with open(os.path.join(ROOT, "src", "favicon.b64"), "w") as f:
        f.write(b64)
    print("wrote", os.path.join(ROOT, "src", "favicon.b64"))


if __name__ == "__main__":
    main()
