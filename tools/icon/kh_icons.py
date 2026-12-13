"""KoolHippo LLC app icon family. Original vector artwork made in code.
Copyright (c) 2026 KoolHippo LLC. All rights reserved."""
import math

OUT = "#2b2160"      # outline ink
LAV = "#a896ff"      # hippo body
LAV_D = "#8b77f2"    # hippo shade
MUZ = "#d9d1ff"      # muzzle
PINK = "#ff9cc2"
NOSE = "#6f5bd6"

MODE = "full"   # full | square (full-bleed, store) | bg (adaptive background) | fg (adaptive foreground)
FG_SCALE = 0.64
SQUARE_SCALE = 0.88

def tile(c1, c2, extra=""):
    if MODE in ("square", "bg", "fg"):
        return (f'<defs><linearGradient id="bg" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="{c1}"/><stop offset="1" stop-color="{c2}"/></linearGradient>'
                f'<radialGradient id="gl" cx="0.3" cy="0.18" r="0.75"><stop offset="0" stop-color="#fff" stop-opacity=".42"/><stop offset=".6" stop-color="#fff" stop-opacity="0"/></radialGradient></defs>'
                f'<rect width="1024" height="1024" fill="url(#bg)"/>{extra}<rect width="1024" height="1024" fill="url(#gl)"/><!--CONTENT-->')
    return f'''<defs>
<linearGradient id="bg" x1="0" y1="0" x2="0.35" y2="1"><stop offset="0" stop-color="{c1}"/><stop offset="1" stop-color="{c2}"/></linearGradient>
<radialGradient id="gl" cx="0.3" cy="0.18" r="0.75"><stop offset="0" stop-color="#fff" stop-opacity=".42"/><stop offset=".6" stop-color="#fff" stop-opacity="0"/></radialGradient>
<clipPath id="tc"><rect x="40" y="40" width="944" height="944" rx="216"/></clipPath>
</defs>
<rect x="40" y="52" width="944" height="944" rx="216" fill="#000" opacity=".18"/>
<rect x="40" y="40" width="944" height="944" rx="216" fill="url(#bg)"/>
<g clip-path="url(#tc)">{extra}<rect x="40" y="40" width="944" height="944" fill="url(#gl)"/></g>
<rect x="62" y="62" width="900" height="900" rx="196" fill="none" stroke="#fff" stroke-opacity=".38" stroke-width="10"/><!--CONTENT-->'''

def star4(cx, cy, r, fill="#ffe27a", stroke=OUT, sw=0):
    k = r * 0.28
    d = (f"M{cx},{cy-r} Q{cx+k},{cy-k} {cx+r},{cy} Q{cx+k},{cy+k} {cx},{cy+r} "
         f"Q{cx-k},{cy+k} {cx-r},{cy} Q{cx-k},{cy-k} {cx},{cy-r}Z")
    s = f' stroke="{stroke}" stroke-width="{sw}" stroke-linejoin="round"' if sw else ""
    return f'<path d="{d}" fill="{fill}"{s}/>'

def paw(x, y, r):
    return (f'<circle cx="{x}" cy="{y}" r="{r+r*0.22}" fill="#fff"/>'
            f'<circle cx="{x}" cy="{y}" r="{r}" fill="{LAV}" stroke="{OUT}" stroke-width="{r*0.16}"/>'
            f'<path d="M{x-r*0.35},{y+r*0.05} v{r*0.4} M{x+r*0.05},{y+r*0.1} v{r*0.4}" stroke="{OUT}" stroke-width="{r*0.1}" stroke-linecap="round" opacity=".55"/>')

def hippo(cx, cy, s, eyes="open", mouth="smile", blush=True, small=False, body=None, muz=None, ear=None):
    LAVc, MUZc, PINKc = body or LAV, muz or MUZ, ear or PINK
    """Hippo head, centered at head middle, 1 unit = s px. Head ~46 x 43 units."""
    ow = 3.6 if small else 3.2
    shapes = ('<circle cx="-14" cy="-15.5" r="6.2"/><circle cx="14" cy="-15.5" r="6.2"/>'
              '<ellipse cx="0" cy="0" rx="23" ry="19"/><ellipse cx="0" cy="9.5" rx="21.5" ry="12.5"/>')
    g = [f'<g transform="translate({cx},{cy}) scale({s})">']
    g.append(f'<ellipse cx="0" cy="24" rx="20" ry="3.2" fill="#000" opacity=".12"/>')
    g.append(f'<g fill="#fff" stroke="#fff" stroke-width="{ow+6}" stroke-linejoin="round">{shapes}</g>')
    g.append(f'<g fill="{OUT}" stroke="{OUT}" stroke-width="{ow}">{shapes}</g>')
    g.append(f'<circle cx="-14" cy="-15.5" r="6.2" fill="{LAVc}"/><circle cx="14" cy="-15.5" r="6.2" fill="{LAVc}"/>')
    g.append(f'<circle cx="-13.2" cy="-14.8" r="3" fill="{PINKc}"/><circle cx="13.2" cy="-14.8" r="3" fill="{PINKc}"/>')
    g.append(f'<ellipse cx="0" cy="0" rx="23" ry="19" fill="{LAVc}"/>')
    g.append('<ellipse cx="-7" cy="-11" rx="9" ry="4.5" fill="#fff" opacity=".28"/>')
    g.append(f'<ellipse cx="0" cy="9.5" rx="21.5" ry="12.5" fill="{MUZc}"/>')
    g.append(f'<path d="M-19,4.5 Q0,-1.5 19,4.5" fill="none" stroke="{LAV_D}" stroke-width="1.2" stroke-linecap="round" opacity=".55"/>')
    ex, ey = 8.6, -5
    for sx in (-1, 1):
        x = sx * ex
        if eyes == "open":
            g.append(f'<ellipse cx="{x}" cy="{ey}" rx="3.3" ry="3.9" fill="{OUT}"/>'
                     f'<circle cx="{x+1.1}" cy="{ey-1.5}" r="1.35" fill="#fff"/><circle cx="{x-1.1}" cy="{ey+1.6}" r=".6" fill="#fff"/>')
        elif eyes == "happy":
            g.append(f'<path d="M{x-3.4},{ey+1.2} Q{x},{ey-3.8} {x+3.4},{ey+1.2}" fill="none" stroke="{OUT}" stroke-width="1.9" stroke-linecap="round"/>')
        elif eyes == "star":
            g.append(star4(x, ey, 5.2, "#ffe27a", OUT, 0.9) + f'<circle cx="{x+1.8}" cy="{ey-1.8}" r=".7" fill="#fff"/>')
        elif eyes == "focus":
            g.append(f'<ellipse cx="{x}" cy="{ey+0.4}" rx="3.1" ry="3.5" fill="{OUT}"/>'
                     f'<circle cx="{x+1}" cy="{ey-1}" r="1.2" fill="#fff"/>'
                     f'<path d="M{x-4},{ey-6.2} L{x+4},{ey-5}" transform="scale({sx},1)" stroke="{OUT}" stroke-width="1.5" stroke-linecap="round"/>' if False else
                     f'<ellipse cx="{x}" cy="{ey+0.4}" rx="3.1" ry="3.5" fill="{OUT}"/><circle cx="{x+1}" cy="{ey-1}" r="1.2" fill="#fff"/>'
                     f'<path d="M{x-sx*4},{ey-6.6} L{x+sx*3.6},{ey-5.2}" stroke="{OUT}" stroke-width="1.5" stroke-linecap="round"/>')
        if blush:
            g.append(f'<ellipse cx="{sx*16.5}" cy="3.5" rx="3.9" ry="2.3" fill="{PINKc}" opacity=".8"/>')
        g.append(f'<ellipse cx="{sx*6.2}" cy="8" rx="1.8" ry="2.5" fill="{NOSE}"/>')
    if mouth == "smile":
        g.append(f'<path d="M-3.6,14.6 Q0,18 3.6,14.6" fill="none" stroke="{OUT}" stroke-width="1.4" stroke-linecap="round"/>')
    elif mouth == "open":
        g.append(f'<path d="M-4.6,13.8 Q0,14.8 4.6,13.8 Q3.6,19.6 0,19.6 Q-3.6,19.6 -4.6,13.8Z" fill="{OUT}"/>'
                 f'<path d="M-2.4,18.2 Q0,16.6 2.4,18.2 Q1.4,19.4 0,19.4 Q-1.4,19.4 -2.4,18.2Z" fill="#ff7aa0"/>')
    g.append('</g>')
    return "".join(g)

def svg(body):
    if MODE == "bg":
        body = body.split("<!--CONTENT-->")[0]
    elif MODE == "square":
        head, content = body.split("<!--CONTENT-->")
        o = 512 * (1 - SQUARE_SCALE)
        body = f'{head}<g transform="translate({o},{o}) scale({SQUARE_SCALE})">{content}</g>'
    elif MODE == "fg":
        head, content = body.split("<!--CONTENT-->")
        o = 512 * (1 - FG_SCALE)
        body = f'<g transform="translate({o},{o}) scale({FG_SCALE})">{content}</g>'
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">{body}</svg>'

def sparkles(pts):
    return "".join(star4(x, y, r, c) for x, y, r, c in pts)

# ---------------------------------------------------------------- apps
def koolhippo(small=False):
    dots = "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".22"/>' for x, y, r in
                   [(170, 820, 60), (880, 200, 80), (860, 860, 40)])
    b = tile("#b9a8ff", "#6c5ce7", dots)
    b += hippo(512, 520, 15 if small else 13.5, "open", "open", small=small)
    if not small:
        b += sparkles([(800, 250, 52, "#ffe27a"), (220, 270, 30, "#fff")])
    return svg(b)

def pochipad(small=False):
    b = tile("#7cc0ff", "#6a5cf0")
    if small:
        return svg(b + hippo(512, 512, 16, "open", "smile", small=True))
    b += hippo(512, 385, 10.2, "open", "open")
    pad = ('<rect x="200" y="610" width="624" height="230" rx="115"/>'
           '<circle cx="315" cy="790" r="120"/><circle cx="709" cy="790" r="120"/>')
    b += f'<g fill="#fff" stroke="#fff" stroke-width="44">{pad}</g><g fill="{OUT}" stroke="{OUT}" stroke-width="24">{pad}</g><g fill="#fbfaff">{pad}</g>'
    b += '<rect x="230" y="630" width="560" height="40" rx="20" fill="#fff" opacity=".9"/>'
    b += f'<g fill="{OUT}"><rect x="275" y="712" width="130" height="44" rx="14"/><rect x="318" y="669" width="44" height="130" rx="14"/></g>'
    for (x, y, c) in [(690, 676, "#ffd166"), (690, 786, "#7ee0b0"), (635, 731, "#ff8fb8"), (745, 731, "#7cc0ff")]:
        b += f'<circle cx="{x}" cy="{y}" r="30" fill="{c}" stroke="{OUT}" stroke-width="9"/>'
    b += '<rect x="472" y="722" width="80" height="22" rx="11" fill="#c9c0f0"/>'
    b += paw(216, 700, 50) + paw(808, 700, 50)
    b += sparkles([(840, 200, 60, "#ffe27a"), (180, 220, 34, "#fff")])
    return svg(b)

def kiramote(small=False):
    b = tile("#ff9ad0", "#9d6cf5", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".16"/>' for x, y, r in [(150, 860, 90), (900, 420, 50)]))
    if small:
        return svg(b + hippo(512, 512, 16, "star", "smile", small=True))
    b += hippo(512, 560, 12.6, "star", "open")
    # speech bubble with heart
    b += (f'<g transform="translate(760,215) rotate(8)"><path d="M-120,-80 h240 a50,50 0 0 1 50,50 v80 a50,50 0 0 1 -50,50 h-120 l-60,55 l8,-55 h-68 a50,50 0 0 1 -50,-50 v-80 a50,50 0 0 1 50,-50Z" fill="#fff" stroke="{OUT}" stroke-width="16" stroke-linejoin="round"/>'
          f'<path d="M0,72 C-70,25 -78,-10 -55,-35 C-35,-55 -10,-45 0,-25 C10,-45 35,-55 55,-35 C78,-10 70,25 0,72Z" transform="translate(0,-15) scale(.9)" fill="#ff6fa5"/></g>')
    b += sparkles([(180, 250, 62, "#ffe27a"), (870, 600, 40, "#fff"), (165, 600, 30, "#fff"), (330, 160, 26, "#fff")])
    return svg(b)

def mochikaba(small=False):
    b = tile("#9df0c4", "#2fb49a", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".2"/>' for x, y, r in [(200, 200, 70), (860, 300, 45), (880, 860, 80)]))
    if small:
        return svg(b + hippo(512, 512, 16, "happy", "open", small=True))
    b += hippo(512, 420, 12, "happy", "open")
    # watermelon slice (flat side up) with a bite
    b += ('<defs><clipPath id="bite"><path d="M0,0 H1024 V1024 H0Z M700,690 m-46,0 a46,46 0 1,0 92,0 a46,46 0 1,0 -92,0"  clip-rule="evenodd"/></clipPath></defs>')
    sl = '<path d="M300,690 H724 A212,212 0 0 1 300,690Z"/>'
    b += f'<g clip-path="url(#bite)"><g fill="#fff" stroke="#fff" stroke-width="44" stroke-linejoin="round">{sl}</g>'
    b += f'<g fill="{OUT}" stroke="{OUT}" stroke-width="22" stroke-linejoin="round">{sl}</g>'
    b += '<path d="M300,690 H724 A212,212 0 0 1 300,690Z" fill="#3fbf5f"/>'
    b += '<path d="M330,690 H694 A182,182 0 0 1 330,690Z" fill="#e9ffd9"/>'
    b += '<path d="M350,690 H674 A162,162 0 0 1 350,690Z" fill="#ff5f7e"/>'
    for (x, y) in [(430, 740), (512, 790), (594, 740), (470, 820), (554, 820), (512, 720)]:
        b += f'<ellipse cx="{x}" cy="{y}" rx="10" ry="15" fill="{OUT}"/>'
    b += '</g>'
    b += paw(318, 700, 50) + paw(706, 700, 50)
    b += sparkles([(840, 170, 50, "#fff"), (175, 520, 32, "#fff")])
    return svg(b)

def note(x, y, sc, c="#fff"):
    return (f'<g transform="translate({x},{y}) scale({sc})" stroke="{OUT}" stroke-width="7" stroke-linejoin="round">'
            f'<path d="M-6,-60 L44,-74 V-46 L-6,-32Z" fill="{c}"/><rect x="-6" y="-60" width="12" height="70" fill="{c}"/>'
            f'<ellipse cx="-22" cy="12" rx="24" ry="18" transform="rotate(-20 -22 12)" fill="{c}"/></g>')

def otonikki(small=False):
    b = tile("#ffd1a6", "#ff7f9e", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".18"/>' for x, y, r in [(870, 860, 90), (150, 180, 60)]))
    s = 16 if small else 12.4
    cx, cy = 512, 540 if not small else 520
    band = (f'<g transform="translate({cx},{cy}) scale({s})"><path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round"/>'
            f'<path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="{OUT}" stroke-width="6.4" stroke-linecap="round"/>'
            f'<path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="#6b4bd1" stroke-width="3.6" stroke-linecap="round"/></g>')
    cups = (f'<g transform="translate({cx},{cy}) scale({s})">' + "".join(
        f'<rect x="{sx*25-5.5}" y="-8" width="11" height="20" rx="5.5" fill="#6b4bd1" stroke="{OUT}" stroke-width="2.6"/>'
        f'<rect x="{sx*25-1.5 - (3 if sx<0 else -0)}" y="-4" width="4.5" height="12" rx="2.2" fill="#ffb3cf"/>' for sx in (-1, 1)) + '</g>')
    b += hippo(cx, cy, s, "happy", "smile", small=small) + band + cups
    if not small:
        b += note(200, 330, 1.7, "#fff") + note(845, 300, 1.35, "#ffe27a")
        b += sparkles([(860, 800, 36, "#fff"), (165, 820, 26, "#fff")])
    return svg(b)

def hondana(small=False):
    b = tile("#7fdcd2", "#3f7fd0")
    if small:
        return svg(b + hippo(512, 512, 16, "open", "smile", small=True))
    b += hippo(512, 380, 10.2, "open", "open")
    # glasses
    b += f'<g transform="translate(512,380) scale(10.2)" fill="#fff" fill-opacity=".25" stroke="{OUT}" stroke-width="1.5"><circle cx="-8.6" cy="-5" r="6.2"/><circle cx="8.6" cy="-5" r="6.2"/><path d="M-2.4,-5.5 Q0,-7.5 2.4,-5.5" fill="none"/></g>'
    books = [(196, 110, 260, "#ff8f8f", 0), (312, 96, 230, "#ffd166", 0), (414, 120, 280, "#b5a6ff", 0),
             (540, 92, 245, "#7ee0b0", 0), (638, 104, 270, "#ff9cc2", 0), (748, 84, 215, "#8fd3ff", 6)]
    base = 870
    for x, w, h, c, rot in books:
        y = base - h
        b += (f'<g transform="rotate({rot} {x+w/2} {base})"><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="16" fill="{c}" stroke="{OUT}" stroke-width="18"/>'
              f'<rect x="{x+16}" y="{y+34}" width="{w-32}" height="16" rx="8" fill="#fff" opacity=".75"/>'
              f'<rect x="{x+16}" y="{y+h-62}" width="{w-32}" height="16" rx="8" fill="#fff" opacity=".75"/></g>')
    b += f'<rect x="150" y="862" width="724" height="46" rx="20" fill="#c98b5a" stroke="{OUT}" stroke-width="18"/>'
    b += paw(360, 600, 46) + paw(664, 600, 46)
    b += sparkles([(845, 190, 50, "#ffe27a"), (180, 230, 30, "#fff")])
    return svg(b)

def taxdesk(small=False):
    b = tile("#5b63d9", "#252a72", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".08"/>' for x, y, r in [(870, 200, 110), (160, 860, 80)]))
    if small:
        b += hippo(512, 530, 15.5, "open", "smile", small=True)
        b += visor(512, 530, 15.5)
        return svg(b)
    # receipt
    b += (f'<g transform="rotate(7 720 600)"><path d="M600,330 H860 V840 l-26,-22 -26,22 -26,-22 -26,22 -26,-22 -26,22 -26,-22 -26,22 -26,-22 -20,22Z" fill="#fff" stroke="{OUT}" stroke-width="18" stroke-linejoin="round"/>'
          + "".join(f'<rect x="640" y="{y}" width="{w}" height="18" rx="9" fill="#c9c6ea"/>' for y, w in [(390, 180), (440, 130), (490, 160), (540, 110)])
          + f'<rect x="640" y="600" width="180" height="8" rx="4" fill="#c9c6ea"/><path d="M660,700 l45,45 l90,-100" fill="none" stroke="#2fbf71" stroke-width="34" stroke-linecap="round" stroke-linejoin="round"/></g>')
    b += hippo(420, 470, 10.6, "open", "smile")
    b += visor(420, 470, 10.6)
    # coins
    for i, y in enumerate((880, 830, 780)):
        b += f'<ellipse cx="250" cy="{y}" rx="110" ry="40" fill="#e0a516" stroke="{OUT}" stroke-width="16"/><ellipse cx="250" cy="{y-14}" rx="110" ry="40" fill="#ffd34d" stroke="{OUT}" stroke-width="16"/>'
    b += ('<g fill="none" stroke="#c88a00" stroke-width="11" stroke-linecap="round"><path d="M276,746 C262,736 226,738 226,756 C226,778 276,770 276,792 C276,812 238,814 222,800"/><path d="M250,726 V818"/></g>')
    b += paw(610, 690, 46)
    b += sparkles([(890, 250, 40, "#ffe27a"), (160, 230, 30, "#fff")])
    return svg(b)

def visor(cx, cy, s):
    return (f'<g transform="translate({cx},{cy}) scale({s})">'
            f'<path d="M-22,-9 Q0,-17 22,-9 L27,-4 Q0,-12 -27,-4Z" fill="#2fbf71" stroke="{OUT}" stroke-width="1.8" stroke-linejoin="round"/>'
            f'<path d="M-22,-9 Q0,-17 22,-9 L22,-13 Q0,-21 -22,-13Z" fill="#1f8f52" stroke="{OUT}" stroke-width="1.8" stroke-linejoin="round"/></g>')

def kurotone(small=False):
    dots = ""
    for gx in range(0, 15):
        for gy in range(0, 15):
            x, y = 520 + gx * 34 + (gy % 2) * 17, 40 + gy * 34
            r = max(0, 13 - (math.hypot(x - 980, y - 40) / 40))
            if r > 1:
                dots += f'<circle cx="{x}" cy="{y}" r="{r:.1f}" fill="#fff" opacity=".22"/>'
    speed = "".join(f'<path d="M{x},984 L{x+40},{y}" stroke="#fff" stroke-opacity=".10" stroke-width="10"/>' for x, y in [(80, 600), (150, 700), (900, 640)])
    b = tile("#3a3458", "#15131f", dots + speed)
    if small:
        return svg(b + hippo(512, 512, 16, "focus", "smile", small=True))
    b += hippo(460, 520, 12, "focus", "smile")
    # G-pen
    b += (f'<g transform="translate(760,520) rotate(32)">'
          f'<rect x="-48" y="-330" width="96" height="290" rx="40" fill="#fff"/>'
          f'<rect x="-40" y="-322" width="80" height="274" rx="34" fill="#1b1a24" stroke="{OUT}" stroke-width="0"/>'
          f'<rect x="-40" y="-130" width="80" height="34" fill="#e5484d"/>'
          f'<path d="M-46,-46 H46 L18,150 L0,190 L-18,150Z" fill="#dfe3ee" stroke="#fff" stroke-width="16" stroke-linejoin="round" paint-order="stroke"/>'
          f'<path d="M-46,-46 H46 L18,150 L0,190 L-18,150Z" fill="#dfe3ee" stroke="{OUT}" stroke-width="10" stroke-linejoin="round"/>'
          f'<path d="M0,40 V180" stroke="{OUT}" stroke-width="8"/><circle cx="0" cy="40" r="14" fill="{OUT}"/></g>')
    b += '<path d="M640,850 C700,820 760,880 830,840" fill="none" stroke="#fff" stroke-width="22" stroke-linecap="round"/>'
    b += paw(700, 590, 46)
    b += sparkles([(190, 210, 46, "#fff"), (330, 140, 22, "#fff")])
    return svg(b)

def stockthumbs(small=False):
    b = tile("#8ef0a8", "#1f9e6e", "".join(f'<rect x="{x}" y="{984-h}" width="90" height="{h}" rx="20" fill="#fff" opacity=".16"/>' for x, h in [(110, 260), (240, 360), (370, 300), (760, 470), (890, 600)]))
    if small:
        return svg(b + hippo(512, 512, 16, "happy", "open", small=True))
    b += hippo(512, 600, 12.2, "happy", "open")
    # rising arrow over the head
    ar = '<path d="M190,330 L380,250 L520,300 L760,160" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
    b += f'<g stroke="{OUT}" stroke-width="84">{ar}</g><g stroke="#fff" stroke-width="56">{ar}</g>'
    b += f'<path d="M700,120 L840,118 L800,250Z" fill="#fff" stroke="{OUT}" stroke-width="14" stroke-linejoin="round"/>'
    b += f'<path d="M190,330 L380,250 L520,300 L760,160" fill="none" stroke="#fff" stroke-width="56" stroke-linecap="round" stroke-linejoin="round"/>'
    # thumbs-up paw
    b += (f'<g transform="translate(810,790) rotate(-8)"><rect x="-74" y="-24" width="148" height="134" rx="54" fill="#fff" stroke="#fff" stroke-width="40"/>'
          f'<rect x="-34" y="-136" width="64" height="140" rx="32" fill="#fff" stroke="#fff" stroke-width="40"/>'
          f'<rect x="-34" y="-136" width="64" height="140" rx="32" fill="{LAV}" stroke="{OUT}" stroke-width="16"/>'
          f'<rect x="-74" y="-24" width="148" height="134" rx="54" fill="{LAV}" stroke="{OUT}" stroke-width="16"/>'
          f'<rect x="-18" y="-20" width="34" height="30" fill="{LAV}"/>'
          f'<path d="M-40,32 h70 M-40,72 h70" stroke="{OUT}" stroke-width="10" stroke-linecap="round" opacity=".45"/></g>')
    b += sparkles([(880, 420, 40, "#ffe27a"), (160, 520, 28, "#fff")])
    return svg(b)

APPS = {
    "koolhippo": ("KoolHippo LLC", koolhippo),
    "pochipad": ("Pochipad", pochipad),
    "kiramote": ("Kiramote", kiramote),
    "mochikaba": ("Mochikaba", mochikaba),
    "otonikki": ("Otonikki", otonikki),
    "hondana": ("Hondana", hondana),
    "taxdesk": ("KoolHippo Tax Desk", taxdesk),
    "kurotone": ("Kurotone", kurotone),
    "stockthumbs": ("StockThumbs", stockthumbs),
}


# ====================================================================== v2: unique app symbols
# Each icon's own symbol is the hero (big, readable at small sizes); the KoolHippo hippo is the
# family mark that appears on every icon, smaller, interacting with the symbol.

def sticker(shape, white=40, ink=20):
    """Draw an SVG shape string with the white sticker rim and dark ink outline behind it."""
    return (f'<g fill="#fff" stroke="#fff" stroke-width="{white}" stroke-linejoin="round">{shape}</g>'
            f'<g fill="{OUT}" stroke="{OUT}" stroke-width="{ink}" stroke-linejoin="round">{shape}</g>')

def gamepad(cx, cy, w):
    k = w / 780.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    pad = (f'<rect x="{X(-390)}" y="{Y(-140)}" width="{780*k}" height="{280*k}" rx="{140*k}"/>'
           f'<circle cx="{X(-250)}" cy="{Y(60)}" r="{150*k}"/><circle cx="{X(250)}" cy="{Y(60)}" r="{150*k}"/>')
    b = sticker(pad, 48 * k, 26 * k) + f'<g fill="#fbfaff">{pad}</g>'
    b += f'<rect x="{X(-350)}" y="{Y(-118)}" width="{700*k}" height="{46*k}" rx="{23*k}" fill="#fff"/>'
    b += (f'<g fill="{OUT}"><rect x="{X(-300)}" y="{Y(-27)}" width="{170*k}" height="{56*k}" rx="{18*k}"/>'
          f'<rect x="{X(-243)}" y="{Y(-84)}" width="{56*k}" height="{170*k}" rx="{18*k}"/></g>')
    for dx, dy, c in [(215, -62, "#ffd166"), (215, 62, "#7ee0b0"), (153, 0, "#ff8fb8"), (277, 0, "#7cc0ff")]:
        b += f'<circle cx="{X(dx)}" cy="{Y(dy)}" r="{38*k}" fill="{c}" stroke="{OUT}" stroke-width="{11*k}"/>'
    b += f'<rect x="{X(-50)}" y="{Y(-12)}" width="{100*k}" height="{26*k}" rx="{13*k}" fill="#c9c0f0"/>'
    return b

def pochipad(small=False):
    b = tile("#7cc0ff", "#5a4ff0")
    if small:
        return svg(b + gamepad(512, 540, 900))
    b += hippo(512, 300, 6.6, "open", "open")
    b += gamepad(512, 620, 800)
    b += paw(150, 600, 44) + paw(874, 600, 44)
    b += sparkles([(860, 190, 54, "#ffe27a"), (165, 200, 30, "#fff")])
    return svg(b)

def star5(cx, cy, ro, ri, rot=-90):
    pts = []
    for i in range(10):
        r = ro if i % 2 == 0 else ri
        a = math.radians(rot + i * 36)
        pts.append(f"{cx + r*math.cos(a):.1f},{cy + r*math.sin(a):.1f}")
    return "M" + " L".join(pts) + "Z"

def kiramote(small=False):
    b = tile("#ff8fcf", "#8f5cf5", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".16"/>' for x, y, r in [(150, 860, 90), (900, 160, 70)]))
    st = f'<path d="{star5(512, 545, 430, 215)}"/>'
    b += f'<g stroke-linejoin="round">{sticker(st, 60, 30)}</g>'
    b += f'<path d="{star5(512, 545, 430, 215)}" fill="#ffd84d" stroke-linejoin="round"/>'
    b += f'<path d="{star5(512, 545, 330, 165)}" fill="#ffe680"/>'
    if small:
        b += (f'<g fill="{OUT}"><ellipse cx="440" cy="560" rx="34" ry="44"/><ellipse cx="584" cy="560" rx="34" ry="44"/></g>'
              f'<path d="M462,650 Q512,700 562,650" fill="none" stroke="{OUT}" stroke-width="26" stroke-linecap="round"/>')
        return svg(b)
    b += hippo(512, 585, 7.2, "star", "open")
    b += sparkles([(180, 230, 60, "#fff"), (860, 640, 44, "#fff"), (150, 620, 30, "#fff"), (840, 220, 34, "#ffe27a")])
    return svg(b)

def mochikaba(small=False):
    b = tile("#9df0c4", "#2aa98f", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".2"/>' for x, y, r in [(200, 200, 70), (860, 300, 45), (880, 860, 80)]))
    if small:
        return svg(b + hippo(512, 512, 16, "happy", "open", small=True))
    # full-body sitting hippo: the pet itself
    body = '<ellipse cx="512" cy="700" rx="270" ry="215"/><ellipse cx="340" cy="880" rx="95" ry="58"/><ellipse cx="684" cy="880" rx="95" ry="58"/>'
    b += '<ellipse cx="512" cy="930" rx="300" ry="30" fill="#000" opacity=".12"/>'
    b += sticker(body, 44, 22) + f'<g fill="{LAV}">{body}</g>'
    b += f'<ellipse cx="512" cy="730" rx="175" ry="150" fill="{MUZ}"/>'
    b += f'<g fill="{PINK}"><ellipse cx="340" cy="888" rx="44" ry="24"/><ellipse cx="684" cy="888" rx="44" ry="24"/></g>'
    b += hippo(512, 370, 10.5, "happy", "open")
    # melon slice held on the belly
    sl = '<path d="M380,700 H644 A132,132 0 0 1 380,700Z"/>'
    b += sticker(sl, 30, 16)
    b += '<path d="M380,700 H644 A132,132 0 0 1 380,700Z" fill="#3fbf5f"/><path d="M400,700 H624 A112,112 0 0 1 400,700Z" fill="#e9ffd9"/><path d="M414,700 H610 A98,98 0 0 1 414,700Z" fill="#ff5f7e"/>'
    for (x, y) in [(470, 735), (512, 770), (554, 735)]:
        b += f'<ellipse cx="{x}" cy="{y}" rx="8" ry="12" fill="{OUT}"/>'
    b += paw(372, 690, 44) + paw(652, 690, 44)
    b += sparkles([(850, 170, 50, "#fff"), (170, 520, 32, "#fff"), (860, 560, 26, "#ffe27a")])
    return svg(b)

def record(cx, cy, r):
    b = sticker(f'<circle cx="{cx}" cy="{cy}" r="{r}"/>', r * 0.13, r * 0.07)
    b += f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#3b2d6b"/>'
    for f in (0.86, 0.72, 0.58):
        b += f'<circle cx="{cx}" cy="{cy}" r="{r*f}" fill="none" stroke="#5a4794" stroke-width="{r*0.03}"/>'
    b += f'<path d="M{cx - r*0.62},{cy - r*0.5} A{r*0.8},{r*0.8} 0 0 1 {cx + r*0.1},{cy - r*0.79}" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="{r*0.06}" stroke-linecap="round"/>'
    b += f'<circle cx="{cx}" cy="{cy}" r="{r*0.38}" fill="#ff8fb3"/><circle cx="{cx}" cy="{cy}" r="{r*0.07}" fill="#3b2d6b"/>'
    return b

def otonikki(small=False):
    b = tile("#ffd1a6", "#ff7396", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".18"/>' for x, y, r in [(870, 860, 90), (150, 180, 60)]))
    if small:
        return svg(b + record(512, 512, 400) + note(512, 560, 2.2, "#fff"))
    b += record(590, 600, 320)
    s, cx, cy = 7.4, 330, 360
    band = (f'<g transform="translate({cx},{cy}) scale({s})">'
            f'<path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="#fff" stroke-width="10" stroke-linecap="round"/>'
            f'<path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="{OUT}" stroke-width="6.4" stroke-linecap="round"/>'
            f'<path d="M-25.5,2 C-27,-34 27,-34 25.5,2" fill="none" stroke="#6b4bd1" stroke-width="3.6" stroke-linecap="round"/>'
            + "".join(f'<rect x="{sx*25-5.5}" y="-8" width="11" height="20" rx="5.5" fill="#6b4bd1" stroke="{OUT}" stroke-width="2.6"/>' for sx in (-1, 1))
            + '</g>')
    b += hippo(cx, cy, s, "happy", "smile") + band
    b += note(830, 250, 1.6, "#fff") + note(200, 800, 1.2, "#ffe27a")
    b += sparkles([(860, 520, 30, "#fff")])
    return svg(b)

def book(cx, cy, w):
    k = w / 760.0
    def P(x, y): return f"{cx + x*k:.1f},{cy + y*k:.1f}"
    cover = f'<path d="M{P(-380,-150)} Q{P(-190,-200)} {P(0,-150)} Q{P(190,-200)} {P(380,-150)} L{P(380,230)} Q{P(190,180)} {P(0,230)} Q{P(-190,180)} {P(-380,230)}Z"/>'
    b = sticker(cover, 46 * k, 24 * k) + f'<g fill="#2f8f8a">{cover}</g>'
    left = f'<path d="M{P(-350,-170)} Q{P(-170,-215)} {P(0,-160)} L{P(0,200)} Q{P(-170,150)} {P(-350,195)}Z" fill="#fffaf0" stroke="{OUT}" stroke-width="{12*k}" stroke-linejoin="round"/>'
    right = f'<path d="M{P(350,-170)} Q{P(170,-215)} {P(0,-160)} L{P(0,200)} Q{P(170,150)} {P(350,195)}Z" fill="#fffaf0" stroke="{OUT}" stroke-width="{12*k}" stroke-linejoin="round"/>'
    b += left + right
    for i, y in enumerate((-100, -40, 20, 80)):
        b += f'<path d="M{P(-300,y+0)} Q{P(-170,y-28)} {P(-50,y+5)}" fill="none" stroke="#c9c3b0" stroke-width="{16*k}" stroke-linecap="round"/>'
        b += f'<path d="M{P(50,y+5)} Q{P(170,y-28)} {P(300,y+0)}" fill="none" stroke="#c9c3b0" stroke-width="{16*k}" stroke-linecap="round"/>'
    b += f'<path d="M{P(160,-185)} V{P(160,-40)[0:0]}" />'
    b += f'<path d="M{P(220,-200)} L{P(220,-20)} L{P(250,-45)} L{P(280,-20)} L{P(280,-200)}Z" fill="#ff6f7d" stroke="{OUT}" stroke-width="{9*k}" stroke-linejoin="round"/>'
    return b

def hondana(small=False):
    b = tile("#7fdcd2", "#3772c8")
    if small:
        return svg(b + book(512, 560, 860))
    b += hippo(512, 330, 7.6, "open", "open")
    b += f'<g transform="translate(512,330) scale(7.6)" fill="#fff" fill-opacity=".25" stroke="{OUT}" stroke-width="1.6"><circle cx="-8.6" cy="-5" r="6.2"/><circle cx="8.6" cy="-5" r="6.2"/><path d="M-2.4,-5.5 Q0,-7.5 2.4,-5.5" fill="none"/></g>'
    b += book(512, 680, 780)
    b += paw(330, 520, 44) + paw(694, 520, 44)
    b += sparkles([(860, 190, 54, "#ffe27a"), (165, 210, 32, "#fff")])
    return svg(b)

def receipt(x0, y0, w, h, check=True):
    k = w / 480.0
    n = 8; step = w / n
    zig = "".join(f" l{step/2:.1f},{-26*k:.1f} l{step/2:.1f},{26*k:.1f}" for _ in range(n))
    shape = f'<path d="M{x0},{y0} H{x0+w} V{y0+h}{"".join(f" l{-step/2:.1f},{-26*k:.1f} l{-step/2:.1f},{26*k:.1f}" for _ in range(n))}Z"/>'
    b = sticker(shape, 44 * k, 22 * k) + shape.replace("<path", '<path fill="#fff"')
    b += f'<rect x="{x0+50*k}" y="{y0+60*k}" width="{240*k}" height="{30*k}" rx="{15*k}" fill="#3b3f9e"/>'
    for i, ww in enumerate((330, 260, 300, 220)):
        y = y0 + (130 + i * 60) * k
        b += f'<rect x="{x0+50*k}" y="{y}" width="{ww*k}" height="{22*k}" rx="{11*k}" fill="#d3d0ee"/>'
        b += f'<rect x="{x0+(400)*k}" y="{y}" width="{40*k}" height="{22*k}" rx="{11*k}" fill="#d3d0ee"/>'
    b += f'<rect x="{x0+50*k}" y="{y0+400*k}" width="{380*k}" height="{8*k}" rx="{4*k}" fill="#d3d0ee"/>'
    if check:
        b += f'<path d="M{x0+150*k},{y0+520*k} l{70*k},{70*k} l{140*k},{-160*k}" fill="none" stroke="#22b864" stroke-width="{56*k}" stroke-linecap="round" stroke-linejoin="round"/>'
    return b

def coin(cx, cy, r):
    b = sticker(f'<circle cx="{cx}" cy="{cy}" r="{r}"/>', r * 0.2, r * 0.12)
    b += f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#f2b51d"/><circle cx="{cx}" cy="{cy}" r="{r*0.78}" fill="#ffd34d"/>'
    k = r / 100.0
    b += (f'<g fill="none" stroke="#c88a00" stroke-width="{13*k}" stroke-linecap="round" transform="translate({cx},{cy}) scale({k})">'
          f'<path d="M26,-30 C12,-42 -28,-40 -28,-18 C-28,4 26,-2 26,20 C26,42 -14,44 -30,30"/><path d="M0,-56 V56"/></g>')
    return b

def taxdesk(small=False):
    b = tile("#5b63d9", "#1f2466", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".08"/>' for x, y, r in [(870, 200, 110), (160, 860, 80)]))
    if small:
        return svg(b + receipt(262, 130, 500, 700) + coin(760, 760, 150))
    b += receipt(330, 120, 470, 690)
    b += hippo(270, 700, 7.2, "open", "smile")
    b += visor(270, 700, 7.2)
    b += paw(390, 640, 40)
    b += coin(790, 800, 120)
    b += sparkles([(880, 190, 40, "#ffe27a"), (170, 250, 30, "#fff")])
    return svg(b)

def gpen(cx, cy, s, rot=32):
    return (f'<g transform="translate({cx},{cy}) rotate({rot}) scale({s})">'
            f'<rect x="-56" y="-400" width="112" height="350" rx="46" fill="#fff"/>'
            f'<rect x="-44" y="-388" width="88" height="326" rx="36" fill="#1b1a24"/>'
            f'<rect x="-44" y="-160" width="88" height="40" fill="#e5484d"/>'
            f'<path d="M-56,-56 H56 L22,170 L0,220 L-22,170Z" fill="#fff" stroke="#fff" stroke-width="26" stroke-linejoin="round"/>'
            f'<path d="M-56,-56 H56 L22,170 L0,220 L-22,170Z" fill="#e3e6ef" stroke="{OUT}" stroke-width="12" stroke-linejoin="round"/>'
            f'<path d="M0,50 V205" stroke="{OUT}" stroke-width="9"/><circle cx="0" cy="50" r="17" fill="{OUT}"/></g>')

def kurotone(small=False):
    dots = ""
    for gx in range(0, 16):
        for gy in range(0, 16):
            x, y = 40 + gx * 34 + (gy % 2) * 17, 470 + gy * 34
            r = max(0, 13 - (math.hypot(x - 40, y - 1000) / 42))
            if r > 1:
                dots += f'<circle cx="{x}" cy="{y}" r="{r:.1f}" fill="#fff" opacity=".25"/>'
    b = tile("#3a3458", "#100e18", dots)
    stroke = '<path d="M180,820 C330,700 520,860 760,700" fill="none" stroke="#fff" stroke-width="46" stroke-linecap="round"/>'
    if small:
        return svg(b + stroke.replace("46", "70") + gpen(560, 470, 1.25, 35))
    b += stroke
    b += '<circle cx="745" cy="710" r="26" fill="#fff"/>'
    b += gpen(650, 430, 1.15, 35)
    # the hippo in manga ink style: white body, black lines
    b += hippo(270, 330, 6.6, "open", "smile", body="#ffffff", muz="#eeeeee", ear="#d9d9d9")
    b += sparkles([(870, 840, 40, "#fff"), (420, 160, 24, "#fff")])
    return svg(b)

def stockthumbs(small=False):
    b = tile("#8ef0a8", "#178a5f")
    bars = [(200, 640), (370, 540), (540, 420), (710, 290)]
    def chart(scale=1.0):
        o = ""
        shape = "".join(f'<rect x="{x}" y="{y}" width="130" height="{880-y}" rx="26"/>' for x, y in bars)
        o += sticker(shape, 40, 20) + f'<g fill="#fff">{shape}</g>'
        for (x, y), c in zip(bars, ("#c8f5d6", "#a4ecbd", "#7fe0a3", "#ffd34d")):
            o += f'<rect x="{x+18}" y="{y+18}" width="94" height="{880-y-36}" rx="16" fill="{c}"/>'
        ar = '<path d="M180,520 L380,400 L540,300 L770,150" fill="none" stroke-linecap="round" stroke-linejoin="round"/>'
        o += f'<g stroke="{OUT}" stroke-width="70">{ar}</g><g stroke="#ff6f7d" stroke-width="44">{ar}</g>'
        o += f'<path d="M700,100 L860,92 L820,250Z" fill="#ff6f7d" stroke="{OUT}" stroke-width="16" stroke-linejoin="round"/>'
        return o
    b += chart()
    if small:
        return svg(b)
    b += hippo(250, 300, 6.0, "happy", "open")
    b += (f'<g transform="translate(372,360) rotate(-10) scale(.55)"><rect x="-74" y="-24" width="148" height="134" rx="54" fill="#fff" stroke="#fff" stroke-width="40"/>'
          f'<rect x="-34" y="-136" width="64" height="140" rx="32" fill="#fff" stroke="#fff" stroke-width="40"/>'
          f'<rect x="-34" y="-136" width="64" height="140" rx="32" fill="{LAV}" stroke="{OUT}" stroke-width="16"/>'
          f'<rect x="-74" y="-24" width="148" height="134" rx="54" fill="{LAV}" stroke="{OUT}" stroke-width="16"/>'
          f'<rect x="-18" y="-20" width="34" height="30" fill="{LAV}"/></g>')
    return svg(b)

APPS.update({
    "pochipad": ("Pochipad", pochipad),
    "kiramote": ("Kiramote", kiramote),
    "mochikaba": ("Mochikaba", mochikaba),
    "otonikki": ("Otonikki", otonikki),
    "hondana": ("Hondana", hondana),
    "taxdesk": ("KoolHippo Tax Desk", taxdesk),
    "kurotone": ("Kurotone", kurotone),
    "stockthumbs": ("StockThumbs", stockthumbs),
})

# ---------------------------------------------------------------- KIRIKABA (video editor), 2026-12-12
def clapper(cx, cy, w, open_deg=-16):
    """Film clapperboard: dark slate with a striped arm opened at the top-left hinge."""
    k = w / 700.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    body = f'<rect x="{X(-350)}" y="{Y(-150)}" width="{700*k}" height="{430*k}" rx="{48*k}"/>'
    arm = f'<rect x="{X(-350)}" y="{Y(-290)}" width="{700*k}" height="{120*k}" rx="{28*k}"/>'
    hinge = f'transform="rotate({open_deg} {X(-330)} {Y(-170)})"'
    b = sticker(body, 46 * k, 24 * k) + f'<g {hinge}>{sticker(arm, 46 * k, 24 * k)}</g>'
    b += f'<rect x="{X(-350)}" y="{Y(-150)}" width="{700*k}" height="{430*k}" rx="{48*k}" fill="#3b2d6b"/>'
    b += f'<rect x="{X(-350)}" y="{Y(-150)}" width="{700*k}" height="{110*k}" fill="#fbfaff"/>'
    stripes = "".join(f'<path d="M{X(-330 + i*140)},{Y(-150)} l{70*k},0 l{-60*k},{110*k} l{-70*k},0Z" fill="{OUT}"/>' for i in range(5))
    b += f'<g clip-path="none">{stripes}</g>'
    arm_fill = f'<rect x="{X(-350)}" y="{Y(-290)}" width="{700*k}" height="{120*k}" rx="{28*k}" fill="#fbfaff"/>'
    arm_str = "".join(f'<path d="M{X(-320 + i*140)},{Y(-290)} l{70*k},0 l{-60*k},{120*k} l{-70*k},0Z" fill="#ff5f7e"/>' for i in range(5))
    b += f'<g {hinge}>{arm_fill}{arm_str}</g>'
    b += f'<circle cx="{X(-330)}" cy="{Y(-170)}" r="{22*k}" fill="#ffd84d" stroke="{OUT}" stroke-width="{8*k}"/>'
    # play triangle on the slate
    b += f'<path d="M{X(-60)},{Y(10)} L{X(110)},{Y(110)} L{X(-60)},{Y(210)}Z" fill="#7ee0b0" stroke="#fff" stroke-width="{14*k}" stroke-linejoin="round"/>'
    return b

def scissors(cx, cy, s, rot=-35):
    g = f'<g transform="translate({cx},{cy}) rotate({rot}) scale({s})">'
    blades = '<path d="M-6,0 L60,-14 L64,-6 L-2,8Z"/><path d="M-6,0 L60,14 L64,6 L-2,-8Z"/>'
    g += f'<g fill="#fff" stroke="#fff" stroke-width="9" stroke-linejoin="round">{blades}</g>'
    g += f'<g fill="{OUT}" stroke="{OUT}" stroke-width="4" stroke-linejoin="round">{blades}</g>'
    g += '<path d="M-4,0 L58,-11 L60,-7 L-2,5Z" fill="#e6e9f5"/><path d="M-4,0 L58,11 L60,7 L-2,-5Z" fill="#cfd5ea"/>'
    for y in (-16, 16):
        g += f'<circle cx="-20" cy="{y}" r="15" fill="#fff"/><circle cx="-20" cy="{y}" r="12" fill="none" stroke="{OUT}" stroke-width="9"/><circle cx="-20" cy="{y}" r="12" fill="none" stroke="#ff8a3d" stroke-width="5"/>'
    g += f'<circle cx="0" cy="0" r="4" fill="#ffd84d" stroke="{OUT}" stroke-width="2"/></g>'
    return g

def kirikaba(small=False):
    b = tile("#ffd166", "#ff6b4a", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".18"/>' for x, y, r in [(170, 170, 70), (880, 880, 90), (900, 260, 40)]))
    if small:
        return svg(b + clapper(512, 560, 820))
    b += clapper(560, 640, 640)
    b += hippo(300, 330, 7.0, "happy", "open")
    b += scissors(770, 270, 3.3)
    b += paw(240, 560, 42)
    b += sparkles([(160, 820, 40, "#fff"), (900, 520, 34, "#fff")])
    return svg(b)

APPS["kirikaba"] = ("KIRIKABA", kirikaba)

# ---------------------------------------------------------------- TOKIKABA (time tracker), 2026-12-12
def hourglass(cx, cy, h, sand=0.62):
    """Hourglass: two honey-gold end caps, glass bulbs, sand mostly fallen (time well spent)."""
    k = h / 800.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    glass = (f'<path d="M{X(-230)},{Y(-330)} L{X(230)},{Y(-330)} C{X(230)},{Y(-150)} {X(60)},{Y(-70)} {X(40)},{Y(0)} '
             f'C{X(60)},{Y(70)} {X(230)},{Y(150)} {X(230)},{Y(330)} L{X(-230)},{Y(330)} '
             f'C{X(-230)},{Y(150)} {X(-60)},{Y(70)} {X(-40)},{Y(0)} C{X(-60)},{Y(-70)} {X(-230)},{Y(-150)} {X(-230)},{Y(-330)}Z"/>')
    caps = (f'<rect x="{X(-300)}" y="{Y(-400)}" width="{600*k}" height="{90*k}" rx="{40*k}"/>'
            f'<rect x="{X(-300)}" y="{Y(310)}" width="{600*k}" height="{90*k}" rx="{40*k}"/>')
    posts = "".join(f'<rect x="{X(sx*262-16)}" y="{Y(-320)}" width="{32*k}" height="{640*k}" rx="{14*k}"/>' for sx in (-1, 1))
    b = sticker(glass + caps + posts, 46 * k, 24 * k)
    b += f'<g fill="#eef6ff" fill-opacity=".92">{glass}</g>'
    # sand: small heap left on top, stream, big heap below
    top_y = -330 + 260 * sand
    b += (f'<path d="M{X(-150 + 120*sand)},{Y(top_y)} L{X(150 - 120*sand)},{Y(top_y)} C{X(90)},{Y(-90)} {X(30)},{Y(-40)} {X(0)},{Y(-10)} '
          f'C{X(-30)},{Y(-40)} {X(-90)},{Y(-90)} {X(-150 + 120*sand)},{Y(top_y)}Z" fill="#ffc94d"/>')
    b += f'<rect x="{X(-7)}" y="{Y(-10)}" width="{14*k}" height="{260*k}" fill="#ffc94d"/>'
    b += (f'<path d="M{X(-215)},{Y(322)} C{X(-200)},{Y(240)} {X(-80)},{Y(150)} {X(0)},{Y(140)} C{X(80)},{Y(150)} {X(200)},{Y(240)} {X(215)},{Y(322)}Z" '
          f'fill="#ffb627"/>')
    b += f'<path d="M{X(-170)},{Y(-280)} C{X(-160)},{Y(-180)} {X(-110)},{Y(-130)} {X(-70)},{Y(-100)}" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="{22*k}" stroke-linecap="round"/>'
    b += "".join(f'<rect x="{X(sx*262-16)}" y="{Y(-320)}" width="{32*k}" height="{640*k}" rx="{14*k}" fill="#c47a2c"/>' for sx in (-1, 1))
    b += (f'<rect x="{X(-300)}" y="{Y(-400)}" width="{600*k}" height="{90*k}" rx="{40*k}" fill="#e39a3b"/>'
          f'<rect x="{X(-300)}" y="{Y(310)}" width="{600*k}" height="{90*k}" rx="{40*k}" fill="#e39a3b"/>'
          f'<rect x="{X(-270)}" y="{Y(-385)}" width="{540*k}" height="{22*k}" rx="{11*k}" fill="#fff" opacity=".35"/>')
    return b

def tokikaba(small=False):
    b = tile("#ff9a9e", "#c4204f", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".16"/>' for x, y, r in [(170, 840, 80), (880, 180, 70), (900, 880, 40)]))
    if small:
        return svg(b + hourglass(512, 520, 800))
    b += hourglass(620, 560, 720)
    b += hippo(300, 360, 7.2, "happy", "smile")
    b += paw(384, 470, 44)
    b += sparkles([(170, 640, 40, "#fff"), (880, 300, 46, "#ffe27a"), (200, 200, 26, "#fff")])
    return svg(b)

APPS["tokikaba"] = ("Tokikaba", tokikaba)

# ---------------------------------------------------------------- MIZUKABA (water reminder), 2026-12-12
def drop_path(cx, cy, h):
    """Water drop, point up, centered on its round belly."""
    k = h / 800.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    return (f'M{X(0)},{Y(-420)} C{X(60)},{Y(-300)} {X(300)},{Y(-110)} {X(300)},{Y(110)} '
            f'C{X(300)},{Y(280)} {X(165)},{Y(380)} {X(0)},{Y(380)} '
            f'C{X(-165)},{Y(380)} {X(-300)},{Y(280)} {X(-300)},{Y(110)} '
            f'C{X(-300)},{Y(-110)} {X(-60)},{Y(-300)} {X(0)},{Y(-420)}Z')

def heart(cx, cy, r, fill="#ff8fb8"):
    return (f'<path d="M{cx},{cy+r*0.9} C{cx-r*1.6},{cy-r*0.1} {cx-r*0.9},{cy-r*1.3} {cx},{cy-r*0.45} '
            f'C{cx+r*0.9},{cy-r*1.3} {cx+r*1.6},{cy-r*0.1} {cx},{cy+r*0.9}Z" fill="{fill}" stroke="{OUT}" stroke-width="{r*0.16}" stroke-linejoin="round"/>')

def swim_ring(cx, cy, rx, ry, w):
    """Pink + white float ring, front half (the hippo sits inside it)."""
    arc = f'M{cx-rx},{cy} A{rx},{ry} 0 0 0 {cx+rx},{cy}'
    b = f'<path d="{arc}" fill="none" stroke="#fff" stroke-width="{w+40}" stroke-linecap="round"/>'
    b += f'<path d="{arc}" fill="none" stroke="{OUT}" stroke-width="{w+18}" stroke-linecap="round"/>'
    b += f'<path d="{arc}" fill="none" stroke="#ff8fb8" stroke-width="{w}" stroke-linecap="round"/>'
    L = 3.14159 * (rx + ry) / 2  # ~half-ellipse length
    seg = L / 7
    b += f'<path d="{arc}" fill="none" stroke="#fff" stroke-width="{w}" stroke-dasharray="{seg:.1f} {seg:.1f}" stroke-dashoffset="{-seg:.1f}"/>'
    b += f'<path d="M{cx-rx+10},{cy+12} A{rx-10},{ry-10} 0 0 0 {cx-rx*0.25},{cy+ry-14}" fill="none" stroke="#fff" stroke-opacity=".6" stroke-width="{w*0.2}" stroke-linecap="round"/>'
    return b

def mizukaba(small=False):
    b = tile("#b6f0ff", "#3a9cf0", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".22"/>' for x, y, r in [(180, 820, 70), (870, 190, 60), (880, 860, 36), (150, 260, 28)]))
    cx, cy, h = 512, 545, 900
    d = drop_path(cx, cy, h)
    k = h / 800.0
    b += sticker(f'<path d="{d}"/>', 46, 24)
    b += f'<path d="{d}" fill="#eefaff"/>'
    b += f'<defs><clipPath id="dc"><path d="{d}"/></clipPath></defs>'
    wy = cy + 70 * k
    wave = (f'M{cx-340*k},{wy} Q{cx-255*k},{wy-34*k} {cx-170*k},{wy} T{cx},{wy} T{cx+170*k},{wy} T{cx+340*k},{wy} '
            f'V{cy+420*k} H{cx-340*k}Z')
    b += f'<g clip-path="url(#dc)"><path d="{wave}" fill="#6fd3ff"/><path d="{wave}" fill="#33aef5" transform="translate(0,{70*k})"/></g>'
    b += f'<path d="M{cx-215*k},{cy+20*k} C{cx-230*k},{cy-80*k} {cx-160*k},{cy-190*k} {cx-95*k},{cy-265*k}" fill="none" stroke="#fff" stroke-width="{30*k}" stroke-linecap="round" opacity=".9"/>'
    if small:
        b += hippo(cx, cy - 5, 8.6, "happy", "open", small=True)
        return svg(b)
    b += hippo(cx, cy - 25 * k, 8.4, "happy", "open")
    b += swim_ring(cx, cy + 80 * k, 215, 95, 62)
    b += paw(cx - 120, cy + 80 * k + 70, 32) + paw(cx + 120, cy + 80 * k + 70, 32)
    b += heart(cx + 200 * k, cy - 215 * k, 36)
    b += sparkles([(845, 640, 40, "#fff"), (180, 300, 30, "#fff")])
    return svg(b)

APPS["mizukaba"] = ("Mizukaba", mizukaba)


# ---------------------------------------------------------------- OKIKABA (alarm clock, Android), 2026-12-12
def alarmclock(cx, cy, d, face=True):
    """Twin-bell alarm clock: mint body, cream face, sunrise hands at 7:00, gold bells and feet."""
    k = d / 800.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    bells = (f'<path d="M{X(-330)},{Y(-200)} A{170*k},{170*k} 0 0 1 {X(-120)},{Y(-390)} Z"/>'
             f'<path d="M{X(330)},{Y(-200)} A{170*k},{170*k} 0 0 0 {X(120)},{Y(-390)} Z"/>')
    feet = (f'<rect x="{X(-260)}" y="{Y(250)}" width="{70*k}" height="{150*k}" rx="{30*k}" transform="rotate(30 {X(-225)} {Y(300)})"/>'
            f'<rect x="{X(190)}" y="{Y(250)}" width="{70*k}" height="{150*k}" rx="{30*k}" transform="rotate(-30 {X(225)} {Y(300)})"/>')
    knob = f'<rect x="{X(-40)}" y="{Y(-410)}" width="{80*k}" height="{70*k}" rx="{20*k}"/>'
    body = f'<circle cx="{cx}" cy="{Y(0)}" r="{330*k}"/>'
    b = sticker(bells + feet + knob + body, 48 * k, 26 * k)
    b += f'<g fill="#ffcf4a">{bells}{feet}{knob}</g>'
    b += f'<path d="M{X(-290)},{Y(-230)} A{120*k},{120*k} 0 0 1 {X(-160)},{Y(-350)}" fill="none" stroke="#fff" stroke-opacity=".7" stroke-width="{22*k}" stroke-linecap="round"/>'
    b += f'<circle cx="{cx}" cy="{Y(0)}" r="{330*k}" fill="#7fd8c4"/>'
    b += f'<circle cx="{cx}" cy="{Y(0)}" r="{262*k}" fill="#fffaf0" stroke="{OUT}" stroke-width="{14*k}"/>'
    for i in range(12):
        a = math.radians(i * 30)
        r1, r2 = (205, 240) if i % 3 == 0 else (222, 240)
        b += (f'<line x1="{X(r1*math.sin(a))}" y1="{Y(-r1*math.cos(a))}" x2="{X(r2*math.sin(a))}" y2="{Y(-r2*math.cos(a))}" '
              f'stroke="{OUT}" stroke-width="{(16 if i % 3 == 0 else 9)*k}" stroke-linecap="round"/>')
    if face:
        # kawaii clock face: happy closed eyes, rosy cheeks, tiny smile
        for sx in (-1, 1):
            b += (f'<path d="M{X(sx*105-30)},{Y(-55)} Q{X(sx*105)},{Y(-95)} {X(sx*105+30)},{Y(-55)}" fill="none" '
                  f'stroke="{OUT}" stroke-width="{16*k}" stroke-linecap="round"/>')
            b += f'<ellipse cx="{X(sx*150)}" cy="{Y(25)}" rx="{42*k}" ry="{24*k}" fill="#ff9cc2" opacity=".75"/>'
        b += (f'<path d="M{X(25)},{Y(118)} Q{X(60)},{Y(160)} {X(95)},{Y(118)}" fill="none" stroke="{OUT}" '
              f'stroke-width="{14*k}" stroke-linecap="round"/>')
    # hands at 7:00 (wake-up time)
    b += f'<line x1="{cx}" y1="{Y(0)}" x2="{X(0)}" y2="{Y(-185)}" stroke="{OUT}" stroke-width="{24*k}" stroke-linecap="round"/>'
    ha = math.radians(210)
    b += f'<line x1="{cx}" y1="{Y(0)}" x2="{X(130*math.sin(ha))}" y2="{Y(-130*math.cos(ha))}" stroke="#ff7a59" stroke-width="{30*k}" stroke-linecap="round"/>'
    b += f'<circle cx="{cx}" cy="{Y(0)}" r="{26*k}" fill="#ff7a59" stroke="{OUT}" stroke-width="{10*k}"/>'
    return b

def heart(cx, cy, r, c="#ff8fb8"):
    return (f'<path d="M{cx},{cy+r*0.9} C{cx-r*1.4},{cy} {cx-r*0.9},{cy-r} {cx},{cy-r*0.35} '
            f'C{cx+r*0.9},{cy-r} {cx+r*1.4},{cy} {cx},{cy+r*0.9}Z" fill="{c}" stroke="#fff" stroke-width="{r*0.22}" stroke-linejoin="round"/>')

def nightcap(cx, cy, s):
    """Soft pastel nightcap that sits on the hippo head (hippo() units, 1 unit = s px)."""
    def P(x, y): return f"{cx + x*s},{cy + y*s}"
    cap = f'<path d="M{P(-20,-14)} Q{P(-6,-44)} {P(26,-40)} Q{P(10,-30)} {P(18,-14)} Z"/>'
    b = (f'<g fill="#fff" stroke="#fff" stroke-width="{8*s}" stroke-linejoin="round">{cap}</g>'
         f'<g fill="{OUT}" stroke="{OUT}" stroke-width="{3.2*s}" stroke-linejoin="round">{cap}</g>'
         f'<g fill="#9fd8ff">{cap}</g>')
    b += f'<rect x="{cx-22*s}" y="{cy-18*s}" width="{42*s}" height="{8*s}" rx="{4*s}" fill="#fff" stroke="{OUT}" stroke-width="{2.4*s}"/>'
    b += f'<circle cx="{cx+27*s}" cy="{cy-40*s}" r="{5.5*s}" fill="#fff" stroke="{OUT}" stroke-width="{2.4*s}"/>'
    b += "".join(f'<circle cx="{cx+x*s}" cy="{cy+y*s}" r="{1.6*s}" fill="#fff"/>' for x, y in [(-4, -28), (6, -34), (4, -22)])
    return b

def okikaba(small=False):
    rays = "".join(f'<path d="M512,1100 L{512+1400*math.cos(math.radians(a))},{1100-1400*math.sin(math.radians(a))} '
                   f'L{512+1400*math.cos(math.radians(a+7))},{1100-1400*math.sin(math.radians(a+7))}Z" fill="#fff" opacity=".13"/>'
                   for a in range(20, 170, 18))
    b = tile("#ffe9a8", "#ff8f7a")
    if small:
        return svg(b + alarmclock(512, 540, 860, face=True))
    b += alarmclock(580, 540, 700)
    b += hippo(265, 715, 7.6, "happy", "open")
    b += nightcap(265, 715, 7.6)
    b += heart(850, 830, 40)
    b += sparkles([(860, 200, 44, "#fff"), (170, 230, 26, "#fff")])
    return svg(b)

APPS["okikaba"] = ("Okikaba", okikaba)

# --- Zenikaba v2 (cuter, simpler): the KoolHippo hippo peeks over a big gold "zeni" coin.
def zeni_coin(cx, cy, r, tilt=0):
    k = r / 100.0
    hole = 24 * k
    shape = f'<circle cx="{cx}" cy="{cy}" r="{r}"/>'
    b = f'<g transform="rotate({tilt} {cx} {cy})">'
    b += sticker(shape, r * 0.16, r * 0.08)
    b += f'<circle cx="{cx}" cy="{cy}" r="{r}" fill="#f0b323"/>'
    b += f'<circle cx="{cx}" cy="{cy+4*k}" r="{r*0.86}" fill="#e3a21a"/>'
    b += f'<circle cx="{cx}" cy="{cy}" r="{r*0.86}" fill="#ffd24a"/>'
    b += f'<rect x="{cx-hole-10*k}" y="{cy-hole-10*k}" width="{2*hole+20*k}" height="{2*hole+20*k}" rx="{10*k}" fill="#f0b323"/>'
    b += f'<rect x="{cx-hole}" y="{cy-hole}" width="{2*hole}" height="{2*hole}" rx="{6*k}" fill="{OUT}"/>'
    b += f'<path d="M{cx-r*0.62},{cy-r*0.30} A{r*0.7},{r*0.7} 0 0 1 {cx-r*0.24},{cy-r*0.64}" fill="none" stroke="#fff" stroke-opacity=".8" stroke-width="{10*k}" stroke-linecap="round"/>'
    b += f'<circle cx="{cx+r*0.5}" cy="{cy+r*0.5}" r="{6*k}" fill="#fff" opacity=".7"/>'
    b += '</g>'
    return b

def zenikaba(small=False):
    b = tile("#d4f57a", "#3fb56a", '<circle cx="860" cy="190" r="120" fill="#fff" opacity=".14"/><circle cx="150" cy="880" r="110" fill="#fff" opacity=".12"/>')
    if small:
        return svg(b + zeni_coin(512, 512, 320))
    b += hippo(512, 296, 9.0, "happy", "smile")
    b += zeni_coin(512, 650, 272)
    b += paw(378, 404, 48)
    b += paw(646, 404, 48)
    b += sparkles([(820, 250, 46, "#fff")])
    return svg(b)

APPS["zenikaba"] = ("Zenikaba", zenikaba)

# ---------------------------------------------------------------- KOHIKABA (coffee finder), 2026-12-12
def bean(cx, cy, r, rot=0, fill="#7a4a2b"):
    return (f'<g transform="translate({cx},{cy}) rotate({rot})">'
            f'<ellipse cx="0" cy="0" rx="{r*0.72}" ry="{r}" fill="#fff"/>'
            f'<ellipse cx="0" cy="0" rx="{r*0.6}" ry="{r*0.86}" fill="{fill}" stroke="{OUT}" stroke-width="{r*0.12}"/>'
            f'<path d="M0,{-r*0.7} C{r*0.3},{-r*0.25} {-r*0.3},{r*0.25} 0,{r*0.7}" fill="none" stroke="#3b2214" stroke-width="{r*0.12}" stroke-linecap="round"/></g>')

# ---- Kohikaba v2 (2026-12-12): "latte bath" hippo. Simpler, bigger, cuter. ----
def kheart(cx, cy, s, fill=PINK, ink=None):
    d = (f"M{cx},{cy+s*0.9} C{cx-s*1.3},{cy+s*0.1} {cx-s*1.0},{cy-s*0.95} {cx},{cy-s*0.35} "
         f"C{cx+s*1.0},{cy-s*0.95} {cx+s*1.3},{cy+s*0.1} {cx},{cy+s*0.9}Z")
    out = f'<path d="{d}" fill="#fff" stroke="#fff" stroke-width="{s*0.5}" stroke-linejoin="round"/>'
    if ink:
        out += f'<path d="{d}" fill="{fill}" stroke="{ink}" stroke-width="{s*0.16}" stroke-linejoin="round"/>'
    else:
        out += f'<path d="{d}" fill="{fill}"/>'
    return out

def latte_bath(cx, cy, w, hippo_s, small=False):
    """A big round cream cup; the KoolHippo hippo soaks in the latte (hippos love water)."""
    k = w / 800.0
    def X(v): return cx + v * k
    def Y(v): return cy + v * k
    rimy, rx, ry = -60, 330, 92
    body = (f'M{X(-330)},{Y(rimy)} L{X(330)},{Y(rimy)} C{X(330)},{Y(230)} {X(190)},{Y(330)} {X(0)},{Y(330)} '
            f'C{X(-190)},{Y(330)} {X(-330)},{Y(230)} {X(-330)},{Y(rimy)}Z')
    handle = f'M{X(318)},{Y(30)} C{X(470)},{Y(10)} {X(480)},{Y(210)} {X(280)},{Y(220)}'
    shape = f'<path d="{body}"/><path d="{handle}" fill="none" stroke-width="{80*k}"/><ellipse cx="{X(0)}" cy="{Y(rimy)}" rx="{rx*k}" ry="{ry*k}"/>'
    b = sticker(shape, 52 * k, 26 * k)
    b += f'<path d="{handle}" fill="none" stroke="#fffaf3" stroke-width="{46*k}" stroke-linecap="round"/>'
    # coffee surface (back half), hippo, then cup + front of the coffee so the hippo sits IN the latte
    crx, cry = (rx - 16) * k, (ry - 14) * k
    b += f'<ellipse cx="{X(0)}" cy="{Y(rimy)}" rx="{crx}" ry="{cry}" fill="#a8633a"/>'
    b += hippo(X(0), Y(rimy - 118), hippo_s, "happy", "smile", small=small)
    b += f'<path d="{body}" fill="#fffaf3"/>'
    lx0, lx1 = X(0) - crx, X(0) + crx
    # front of the latte: foam swirl rising around the hippo's chin
    b += (f'<path d="M{lx0},{Y(rimy)} A{crx},{cry} 0 0 0 {lx1},{Y(rimy)} '
          f'C{X(250)},{Y(rimy-40)} {X(170)},{Y(rimy-10)} {X(110)},{Y(rimy-22)} '
          f'C{X(40)},{Y(rimy+4)} {X(-40)},{Y(rimy+4)} {X(-110)},{Y(rimy-22)} '
          f'C{X(-170)},{Y(rimy-10)} {X(-250)},{Y(rimy-40)} {lx0},{Y(rimy)}Z" fill="#a8633a"/>')
    b += (f'<path d="M{X(-250)},{Y(rimy+18)} A{crx*0.8},{cry*0.62} 0 0 0 {X(250)},{Y(rimy+18)} '
          f'C{X(180)},{Y(rimy+4)} {X(120)},{Y(rimy+14)} {X(70)},{Y(rimy+10)} C{X(20)},{Y(rimy+30)} {X(-20)},{Y(rimy+30)} {X(-70)},{Y(rimy+10)} '
          f'C{X(-120)},{Y(rimy+14)} {X(-180)},{Y(rimy+4)} {X(-250)},{Y(rimy+18)}Z" fill="#f2d2ad"/>')
    b += f'<path d="M{X(-330)},{Y(rimy)} A{rx*k},{ry*k} 0 0 0 {X(330)},{Y(rimy)}" fill="none" stroke="{OUT}" stroke-width="{22*k}"/>'
    if not small:
        # little hippo paws holding the rim
        for sx in (-1, 1):
            px, py = X(sx * 200), Y(rimy + 62)
            b += (f'<ellipse cx="{px}" cy="{py}" rx="{58*k}" ry="{44*k}" fill="#fff"/>'
                  f'<ellipse cx="{px}" cy="{py}" rx="{46*k}" ry="{33*k}" fill="{LAV}" stroke="{OUT}" stroke-width="{14*k}"/>'
                  f'<path d="M{px-14*k},{py+6*k} v{16*k} M{px+14*k},{py+6*k} v{16*k}" stroke="{OUT}" stroke-width="{8*k}" stroke-linecap="round" opacity=".6"/>')
        b += f'<path d="M{X(-262)},{Y(90)} C{X(-250)},{Y(180)} {X(-200)},{Y(245)} {X(-130)},{Y(285)}" fill="none" stroke="#fff" stroke-width="{30*k}" stroke-linecap="round"/>'
        b += kheart(X(40), Y(175), 70 * k, PINK, OUT)
    return b

def kohikaba(small=False):
    b = tile("#ffd7a8", "#c97447", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".14"/>'
                                           for x, y, r in [(150, 860, 90), (900, 150, 110)]))
    if small:
        return svg(b + latte_bath(512, 560, 820, 8.6, small=True))
    b += latte_bath(500, 600, 760, 8.2)
    # steam that curls into little hearts
    b += kheart(800, 250, 46) + kheart(870, 360, 28)
    b += sparkles([(210, 230, 38, "#fff")])
    return svg(b)

APPS["kohikaba"] = ("Kohikaba", kohikaba)

# ---- Kohikaba v3 (2026-12-12, user ask): the KoolHippo hippo + COFFEE BEANS, still soaking in its latte.
def kohikaba(small=False):
    b = tile("#ffd7a8", "#c97447", "".join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" opacity=".14"/>'
                                           for x, y, r in [(150, 860, 90), (900, 150, 110)]))
    if small:
        return svg(b + latte_bath(512, 560, 820, 8.6, small=True) + bean(840, 250, 70, 28))
    b += latte_bath(500, 610, 740, 8.0)
    # roasted coffee beans tumbling around the cup + steam hearts
    b += bean(190, 250, 62, -30) + bean(840, 250, 70, 28) + bean(880, 440, 44, 60) + bean(150, 470, 40, 15)
    b += kheart(700, 170, 34)
    b += sparkles([(300, 140, 30, "#fff")])
    return svg(b)

APPS["kohikaba"] = ("Kohikaba", kohikaba)
