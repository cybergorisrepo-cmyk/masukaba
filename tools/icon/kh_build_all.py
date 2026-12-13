"""KoolHippo LLC icon + logo pack for every platform.
Copyright (c) 2026 KoolHippo LLC. All rights reserved.

python3 build_all.py OUTDIR
Per app:  windows/<key>.ico           16-256 px (simplified art at 16-32 px)
          macos/<key>.icns            16-1024 px, Big Sur grid (824 px body on 1024 canvas)
          macos/<key>-mac-1024.png
          linux/hicolor/<n>x<n>/apps/koolhippo-<key>.png, scalable/apps/koolhippo-<key>.svg
          linux/koolhippo-<key>.desktop
          png/<key>-<n>.png           plain sizes 16-1024
          logo/<key>-logo.svg/.png    horizontal lockup (icon + name + "by KoolHippo LLC"), light
          logo/<key>-logo-dark.png    same on dark backgrounds
          logo/<key>-logo-stacked.png icon above name (splash screens, store pages)
          android/ (Android apps)     adaptive layers per density + Play 512 icon
Wordmarks use Fredoka (SIL Open Font License 1.1), converted to outlines, so the SVGs need no font.
"""
import io, os, sys, shutil
import cairosvg
from PIL import Image
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import kh_icons as icons

FONT_DIR = os.environ.get("KH_FONTS", "/home/user/fonts")
OUT = sys.argv[1] if len(sys.argv) > 1 else "/tmp/khpack"

# key: (display name, what it does, brand color, platforms)
D, A = "desktop", "android"
APPS = {
    "koolhippo":   ("KoolHippo",     "KoolHippo LLC",            "#6c5ce7", {D}),
    "pochipad":    ("Pochipad",      "gamepad desktop control",  "#5a4ff0", {D}),
    "kiramote":    ("Kiramote",      "emote maker",              "#b45ad9", {D}),
    "mochikaba":   ("Mochikaba",     "desktop hippo pet",        "#22977f", {D}),
    "otonikki":    ("Otonikki",      "music player + song diary", "#f0607f", {D}),
    "hondana":     ("Hondana",       "ebook pipeline",           "#3772c8", {D}),
    "taxdesk":     ("Tax Desk",      "tax + audit records",      "#2a3091", {D}),
    "tokikaba":    ("Tokikaba",      "time tracker",             "#c4204f", {D}),
    "kirikaba":    ("Kirikaba",      "video editor",             "#ec5a3c", {D}),
    "kurotone":    ("Kurotone",      "manga studio",             "#1d1b2b", {D, A}),
    "stockthumbs": ("StockThumbs",   "stock tracker",            "#178a5f", {D}),
    "mizukaba":    ("Mizukaba",      "water reminder",           "#2f8be0", {A}),
    "zenikaba":    ("Zenikaba",      "expense tracker",          "#2f9e58", {A}),
    "okikaba":     ("Okikaba",       "alarm clock",              "#e0736a", {A}),
    "kohikaba":    ("Kohikaba",      "coffee shop finder",       "#a8633a", {A}),
}
INK = "#2b2160"

def fn(key):
    return icons.APPS[key][1]

def png(svg, w, h=None):
    return Image.open(io.BytesIO(cairosvg.svg2png(bytestring=svg.encode(), output_width=w, output_height=h or w))).convert("RGBA")

def icon(key, size, small=None):
    return png(fn(key)(size <= 32 if small is None else small), size)

def inner(svg):
    """Strip the outer <svg> so the icon can be nested inside another drawing."""
    return svg[svg.index(">") + 1: svg.rindex("</svg>")]

# --------------------------------------------------------------- text as outlines
_fonts = {}
def text_path(text, weight, size, x, y, anchor="start"):
    f = _fonts.get(weight) or _fonts.setdefault(weight, TTFont(os.path.join(FONT_DIR, f"Fredoka-{weight}.ttf")))
    gs, cmap, upm = f.getGlyphSet(), f.getBestCmap(), f["head"].unitsPerEm
    k = size / upm
    names = [cmap[ord(c)] for c in text]
    width = sum(gs[n].width for n in names) * k
    if anchor == "middle": x -= width / 2
    ds, pen_x = [], x
    for n in names:
        p = SVGPathPen(gs)
        gs[n].draw(TransformPen(p, (k, 0, 0, -k, pen_x, y)))
        ds.append(p.getCommands()); pen_x += gs[n].width * k
    return " ".join(ds), width

# --------------------------------------------------------------- logos
def logo_svg(key, dark=False, stacked=False):
    name, what, color, _ = APPS[key]
    ic = inner(fn(key)())
    fg = "#ffffff" if dark else color
    sub = "#cfc8ff" if dark else "#7a7499"
    if stacked:
        W, H = 1000, 1120
        d1, w1 = text_path(name, "Bold", 150, W / 2, 900, "middle")
        d2, w2 = text_path("by KoolHippo LLC", "SemiBold", 58, W / 2, 1010, "middle")
        body = f'<g transform="translate({(W-720)/2},40) scale({720/1024})">{ic}</g>'
    else:
        H = 400
        d1, w1 = text_path(name, "Bold", 168, 430, 232)
        d2, w2 = text_path("by KoolHippo LLC", "SemiBold", 62, 436, 322)
        W = int(430 + max(w1, w2) + 50)
        body = f'<g transform="translate(20,20) scale({360/1024})">{ic}</g>'
    stroke = "" if dark else f'<path d="{d1}" fill="none" stroke="#fff" stroke-width="16" stroke-linejoin="round"/>'
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}">'
            f'<title>{name} logo, KoolHippo LLC</title>{body}{stroke}'
            f'<path d="{d1}" fill="{fg}"/><path d="{d2}" fill="{sub}"/></svg>'), W, H

# --------------------------------------------------------------- per platform
MAC_BODY = 824 / 944   # Apple Big Sur grid: 824 px rounded body on a 1024 canvas (ours is 944)
def mac_svg(key, small=False):
    s = fn(key)(small)
    o = 512 * (1 - MAC_BODY)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">'
            f'<g transform="translate({o},{o}) scale({MAC_BODY})">{inner(s)}</g></svg>')

ICNS_TYPES = [("icp4", 16), ("icp5", 32), ("icp6", 64), ("ic07", 128), ("ic08", 256), ("ic09", 512),
              ("ic10", 1024), ("ic11", 32), ("ic12", 64), ("ic13", 256), ("ic14", 512)]
def write_icns(path, ims):
    """Every macOS slot (1x and Retina 2x) as PNG data, like Apple's iconutil makes."""
    import struct
    chunks = b""
    for t, s in ICNS_TYPES:
        b = io.BytesIO(); ims[s].save(b, "PNG", optimize=True); d = b.getvalue()
        chunks += t.encode() + struct.pack(">I", len(d) + 8) + d
    open(path, "wb").write(b"icns" + struct.pack(">I", len(chunks) + 8) + chunks)

DESKTOP_ENTRY = """[Desktop Entry]
Type=Application
Name={name}
Comment={what} by KoolHippo LLC
Exec={exe}
Icon=koolhippo-{key}
Terminal=false
StartupNotify=true
StartupWMClass={name}
Categories={cats}
"""
CATS = {"pochipad": "Utility;", "kiramote": "Graphics;", "mochikaba": "Amusement;", "otonikki": "AudioVideo;Audio;Player;",
        "hondana": "Office;", "taxdesk": "Office;Finance;", "tokikaba": "Office;ProjectManagement;", "kirikaba": "AudioVideo;Video;AudioVideoEditing;",
        "kurotone": "Graphics;2DGraphics;RasterGraphics;", "stockthumbs": "Office;Finance;", "koolhippo": "Utility;"}

def build(key):
    name, what, color, plats = APPS[key]
    root = os.path.join(OUT, key)
    shutil.rmtree(root, ignore_errors=True)
    for sub in ("png", "logo"): os.makedirs(f"{root}/{sub}", exist_ok=True)
    open(f"{root}/{key}.svg", "w").write(fn(key)()); open(f"{root}/{key}-small.svg", "w").write(fn(key)(True))
    for s in (16, 24, 32, 48, 64, 128, 256, 512, 1024):
        icon(key, s).save(f"{root}/png/{key}-{s}.png", optimize=True)
    # logos
    for tag, kw in (("logo", {}), ("logo-dark", {"dark": True}), ("logo-stacked", {"stacked": True})):
        sv, W, H = logo_svg(key, **kw)
        open(f"{root}/logo/{key}-{tag}.svg", "w").write(sv)
        png(sv, W * 2, H * 2).save(f"{root}/logo/{key}-{tag}.png", optimize=True)
    if D in plats:
        os.makedirs(f"{root}/windows", exist_ok=True); os.makedirs(f"{root}/macos", exist_ok=True)
        ico = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
        ims = [icon(key, s) for s in ico]
        ims[-1].save(f"{root}/windows/{key}.ico", sizes=[(s, s) for s in ico], append_images=ims[:-1])
        mac = {s: png(mac_svg(key, s <= 32), s) for s in (16, 32, 64, 128, 256, 512, 1024)}
        write_icns(f"{root}/macos/{key}.icns", mac)
        mac[1024].save(f"{root}/macos/{key}-mac-1024.png", optimize=True)
        L = f"{root}/linux/hicolor"
        for s in (16, 22, 24, 32, 48, 64, 128, 256, 512):
            os.makedirs(f"{L}/{s}x{s}/apps", exist_ok=True)
            icon(key, s).save(f"{L}/{s}x{s}/apps/koolhippo-{key}.png", optimize=True)
        os.makedirs(f"{L}/scalable/apps", exist_ok=True)
        open(f"{L}/scalable/apps/koolhippo-{key}.svg", "w").write(fn(key)())
        open(f"{root}/linux/koolhippo-{key}.desktop", "w").write(
            DESKTOP_ENTRY.format(name="KoolHippo Tax Desk" if key == "taxdesk" else name, what=what[0].upper() + what[1:], key=key,
                                 exe=key, cats=CATS.get(key, "Utility;")))
    if A in plats:
        R = f"{root}/android/res"
        for dens, px in {"mdpi": 108, "hdpi": 162, "xhdpi": 216, "xxhdpi": 324, "xxxhdpi": 432}.items():
            d = f"{R}/mipmap-{dens}"; os.makedirs(d, exist_ok=True)
            for mode, nm in (("fg", "foreground"), ("bg", "background")):
                icons.MODE = mode
                try: im = png(fn(key)(), px)
                finally: icons.MODE = "full"
                (im if mode == "fg" else im.convert("RGB")).save(f"{d}/ic_launcher_{nm}.png", optimize=True)
        icons.MODE = "square"
        try: png(fn(key)(), 512).convert("RGB").save(f"{root}/android/play-store-icon-512.png", optimize=True)
        finally: icons.MODE = "full"

if __name__ == "__main__":
    for k in (sys.argv[2:] or APPS):
        build(k); print("built", k)
