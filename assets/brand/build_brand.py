"""Build the Open Parakeet logo files from one geometry.

Writes SVGs into this folder. PNG / ICO files are made afterwards by render.py
(it needs a renderer such as headless Chrome).

Usage: python build_brand.py <Outfit variable font .ttf>
Outfit is SIL Open Font License 1.1 (https://github.com/Outfitio/Outfit-Fonts);
the wordmark is converted to outlines, so the font is not needed to view the logo.
"""
import math
import sys
from pathlib import Path

from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

HERE = Path(__file__).parent
GREEN = "#3dd68c"   # brand green (also the app's accent)
YELLOW = "#f5c542"  # beak
INK = "#0b100d"     # near-black, for text on light backgrounds
PAPER = "#f4f7f5"   # near-white, for text on dark backgrounds
TILE = "#0e1411"    # app-icon tile


def circ(cx, cy, r):
    return f"M{cx - r:g},{cy:g} a{r:g},{r:g} 0 1,0 {2 * r:g},0 a{r:g},{r:g} 0 1,0 {-2 * r:g},0Z"


def on_circle(cx, cy, r, deg):
    a = math.radians(deg)
    return f"{cx + r * math.cos(a):.2f},{cy + r * math.sin(a):.2f}"


def mark_paths(small=False, body=GREEN, beak=YELLOW, dx=0.0, dy=0.0, k=1.0):
    """The Parakeet P on a 256 grid: a rounded stem, a round bowl that is the
    bird's head, the counter as its eye, and a hooked beak off the bowl.
    `small` opens the eye and enlarges the beak so they survive 16 px."""
    bx, by, br = 140, 106, 70
    eye_r = 24 if small else 18
    ex, ey = (150, 98) if small else (150, 96)
    beak_tip = "Q240,90 238,152 Q220,130" if small else "Q236,92 234,146 Q218,128"
    g = f'<g transform="translate({dx:g},{dy:g}) scale({k:g})">'
    g += f'<path fill="{body}" d="M56,58 a20,20 0 0,1 40,0 V206 a20,20 0 0,1 -40,0Z"/>'
    g += f'<path fill="{body}" fill-rule="evenodd" d="{circ(bx, by, br)} {circ(ex, ey, eye_r)}"/>'
    g += (f'<path fill="{beak}" d="M{on_circle(bx, by, br, -22)} {beak_tip} '
          f'{on_circle(bx, by, br, 18)} Z"/>')
    return g + "</g>"


# Mark bounds on the 256 grid are about x 56..236, y 36..226; shift it to sit
# optically centred (a touch above the geometric centre).
CENTER = dict(dx=-18, dy=-4)


def svg(w, h, body, title, y0=0):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 {y0:g} {w:g} {h:g}" '
            f'width="{w:g}" height="{h:g}" role="img" aria-label="{title}">'
            f"<title>{title}</title>{body}</svg>\n")


def wordmark_path(font_path, text, cap_height, x0, baseline, weight=600, tracking=0.0):
    font = TTFont(font_path)
    if "fvar" in font:
        font = instantiateVariableFont(font, {"wght": weight})
    cmap, glyphs, hmtx = font.getBestCmap(), font.getGlyphSet(), font["hmtx"]
    s = cap_height / font["OS/2"].sCapHeight
    pen = SVGPathPen(glyphs)
    x = x0
    for ch in text:
        name = cmap.get(ord(ch))
        if name is None:
            raise SystemExit(f"font has no glyph for {ch!r}")
        glyphs[name].draw(TransformPen(pen, (s, 0, 0, -s, x, baseline)))
        x += hmtx[name][0] * s + tracking
    return pen.getCommands(), x - tracking


def main():
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    font = sys.argv[1]
    out = {}
    out["logo.svg"] = svg(256, 256, mark_paths(**CENTER), "Open Parakeet")
    out["logo-small.svg"] = svg(256, 256, mark_paths(small=True, **CENTER), "Open Parakeet")
    out["logo-mono.svg"] = svg(256, 256, mark_paths(body="currentColor", beak="currentColor", **CENTER),
                               "Open Parakeet")
    # app icon: the mark on a dark rounded tile (Windows / favicon)
    for name, small in (("icon.svg", False), ("icon-small.svg", True)):
        k = 0.78 if not small else 0.86
        off = 128 - 128 * k
        tile = f'<rect width="256" height="256" rx="56" fill="{TILE}"/>'
        out[name] = svg(256, 256, tile + mark_paths(small=small, dx=off - 18 * k, dy=off - 4 * k, k=k),
                        "Open Parakeet")
    # horizontal lockups: mark + outlined wordmark
    for name, color in (("lockup-light.svg", INK), ("lockup-dark.svg", PAPER)):
        d, end = wordmark_path(font, "Open Parakeet", cap_height=92, x0=256, baseline=172, tracking=-1.5)
        width = math.ceil(end + 24)
        body = mark_paths(dx=-20, dy=-4) + f'<path fill="{color}" d="{d}"/>'
        out[name] = svg(width, 216, body, "Open Parakeet", y0=20)
    # social / Open Graph card, 1280x640: lockup centred, tagline under it
    k, cap, cy = 0.95, 80, 280
    d, end = wordmark_path(font, "Open Parakeet", cap_height=cap, x0=0, baseline=0, tracking=-1.2)
    tag, tend = wordmark_path(font, "Floating AI interview copilot for Windows", cap_height=30,
                              x0=0, baseline=0, weight=400)
    lock_w = 216 * k + end
    lx = (1280 - lock_w) / 2
    card = (f'<rect width="1280" height="640" fill="{TILE}"/>'
            + mark_paths(dx=lx - 56 * k, dy=cy - 131 * k, k=k)
            + f'<path fill="{PAPER}" transform="translate({lx + 216 * k:.1f},{cy + cap / 2:.1f})" d="{d}"/>'
            + f'<path fill="#9fb3a8" transform="translate({(1280 - tend) / 2:.1f},{cy + 190})" d="{tag}"/>')
    out["social-card.svg"] = svg(1280, 640, card, "Open Parakeet")
    for name, text in out.items():
        (HERE / name).write_text(text, encoding="utf-8")
        print("wrote", name)


if __name__ == "__main__":
    main()
