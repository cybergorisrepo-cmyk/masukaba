"""Masukaba app icon: the KoolHippo hippo peeking out of a little square box (masu)
whose front is a QR-style pattern. Original vector artwork made in code.
Copyright (c) 2026 KoolHippo LLC. All rights reserved (the icon art is NOT covered by
the source-code license; see BRAND-NOTICE.md).

    python3 tools/icon/icon_masukaba.py OUTDIR      # writes the full per-platform pack
"""
import os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kh_icons as icons
from kh_icons import tile, hippo, paw, sparkles, svg, OUT

AMBER = "#f2a93b"

# A fixed, decorative 9x9 "QR-ish" face (not a real code; three finder corners + dots).
FACE = [
    "111101111",
    "100100001",
    "101000101",
    "100110001",
    "111101111",
    "000010100",
    "111011010",
    "100100110",
    "111010101",
]


def finder(x, y, c):
    """QR finder square (7 units in a real code, drawn here at 3 cells)."""
    return (f'<rect x="{x}" y="{y}" width="{3*c}" height="{3*c}" rx="{c*0.55}" fill="{OUT}"/>'
            f'<rect x="{x+c*0.5}" y="{y+c*0.5}" width="{2*c}" height="{2*c}" rx="{c*0.35}" fill="#fff"/>'
            f'<rect x="{x+c*0.95}" y="{y+c*0.95}" width="{c*1.1}" height="{c*1.1}" rx="{c*0.25}" fill="{OUT}"/>')


def box(cx, cy, w, small=False):
    """The masu: a chunky rounded square box, front face patterned like a QR code."""
    h = w * 0.98
    x0, y0 = cx - w / 2, cy - h / 2
    r = w * 0.12
    b = (f'<rect x="{x0-14}" y="{y0-14}" width="{w+28}" height="{h+28}" rx="{r+14}" fill="#fff"/>'
         f'<rect x="{x0}" y="{y0+12}" width="{w}" height="{h}" rx="{r}" fill="#d98a1f"/>'
         f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" rx="{r}" fill="#fff6e3" stroke="{OUT}" stroke-width="{w*0.028}"/>')
    # rim of the box (top edge)
    b += f'<rect x="{x0-w*0.03}" y="{y0-w*0.02}" width="{w*1.06}" height="{w*0.1}" rx="{w*0.05}" fill="{AMBER}" stroke="{OUT}" stroke-width="{w*0.024}"/>'
    pad = w * 0.13
    grid = 3 if small else 9
    c = (w - 2 * pad) / (3 if small else 9)
    gx, gy = x0 + pad, y0 + w * 0.15
    if small:
        return b + finder(gx, gy, c * 0.9)
    b += finder(gx, gy, c) + finder(gx + 6 * c, gy, c) + finder(gx, gy + 6 * c, c)
    for j, row in enumerate(FACE):
        for i, v in enumerate(row):
            if v == "1" and not ((i < 4 and j < 4) or (i > 4 and j < 4) or (i < 4 and j > 4)):
                b += f'<rect x="{gx+i*c+c*0.1}" y="{gy+j*c+c*0.1}" width="{c*0.8}" height="{c*0.8}" rx="{c*0.2}" fill="{OUT}"/>'
    return b


def masukaba(small=False):
    b = tile("#ffe9a3", AMBER, "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".16"/>'
                                         for x, y, r in [(150, 860, 100), (890, 170, 120)]))
    if small:
        return svg(b + hippo(512, 330, 8.4, "happy", "smile", small=True) + box(512, 650, 600, small=True))
    b += hippo(512, 330, 8.6, "open", "open")
    b += box(512, 650, 540)
    b += paw(392, 384 + 40, 44) + paw(632, 384 + 40, 44)
    b += sparkles([(830, 250, 50, "#fff"), (200, 260, 32, "#fff")])
    return svg(b)


icons.APPS["masukaba"] = ("Masukaba", masukaba)

if __name__ == "__main__":
    import kh_build_all as kb
    kb.APPS["masukaba"] = ("Masukaba", "QR code maker", "#d9821a", {kb.D, kb.A})
    kb.OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/masukaba-icons"
    kb.build("masukaba")
    print("built", kb.OUT)
