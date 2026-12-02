import math
import os
import sys
from PIL import Image, ImageDraw

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "apps", "shell", "icons", "tray")
PNG = os.path.join(ROOT, "png")
U = 64
K = 8
STATES = ["idle", "running", "needs", "error"]
SIZES = {"light": [16, 20, 24, 32], "dark": [16, 20, 24, 32], "mid": [32]}

PALETTE = {
    "light": {"gray": "#5B6270", "teal": "#0E7490", "amber": "#F59E0B", "red": "#DC2626", "ink": "#FFFFFF"},
    "dark": {"gray": "#D4D9E0", "teal": "#38BDF8", "amber": "#FBBF24", "red": "#EF4444", "ink": "#FFFFFF"},
    "mid": {"gray": "#8A919B", "teal": "#1799BD", "amber": "#F59E0B", "red": "#E02F2F", "ink": "#FFFFFF"},
}

CX = CY = 32.0
RING_R = 22.0
RING_W = 6.0
DOT_ANGLE = -45.0
DOT_R = 7.0
ARC_R = 10.5
ARC_W = 5.0
ARC_FROM = -10.0
ARC_TO = 110.0
BADGE = {"needs": (48.5, 48.5, 10.0), "error": (47.5, 47.5, 12.5)}
HALO = 3.0


def polar(r, deg, cx=CX, cy=CY):
    a = math.radians(deg)
    return cx + r * math.cos(a), cy + r * math.sin(a)


def rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4)) + (255,)


def circle(d, cx, cy, r, fill):
    d.ellipse([(cx - r) * K, (cy - r) * K, (cx + r) * K, (cy + r) * K], fill=fill)


def layer():
    im = Image.new("RGBA", (U * K, U * K), (0, 0, 0, 0))
    return im, ImageDraw.Draw(im)


def ring_color(state, p):
    if state == "idle":
        return p["gray"]
    return p["teal"]


def render(state, p):
    base, d = layer()
    col = rgb(ring_color(state, p))
    d.ellipse([(CX - RING_R - RING_W / 2) * K, (CY - RING_R - RING_W / 2) * K, (CX + RING_R + RING_W / 2) * K, (CY + RING_R + RING_W / 2) * K], fill=col)
    d.ellipse([(CX - RING_R + RING_W / 2) * K, (CY - RING_R + RING_W / 2) * K, (CX + RING_R - RING_W / 2) * K, (CY + RING_R - RING_W / 2) * K], fill=(0, 0, 0, 0))
    if state in BADGE:
        bx, by, br = BADGE[state]
        circle(d, bx, by, br + HALO, (0, 0, 0, 0))
    dx, dy = polar(RING_R, DOT_ANGLE)
    circle(d, dx, dy, DOT_R, col)
    if state == "running":
        for a in (ARC_FROM, ARC_TO):
            ex, ey = polar(ARC_R, a)
            circle(d, ex, ey, ARC_W / 2, col)
        d.arc([(CX - ARC_R - ARC_W / 2) * K, (CY - ARC_R - ARC_W / 2) * K, (CX + ARC_R + ARC_W / 2) * K, (CY + ARC_R + ARC_W / 2) * K], ARC_FROM, ARC_TO, fill=col, width=int(ARC_W * K))
    if state in BADGE:
        bx, by, br = BADGE[state]
        fill = rgb(p["amber"] if state == "needs" else p["red"])
        circle(d, bx, by, br, fill)
        if state == "error":
            ink = rgb(p["ink"])
            d.rounded_rectangle([(bx - 1.8) * K, (by - 6.2) * K, (bx + 1.8) * K, (by + 1.6) * K], radius=1.6 * K, fill=ink)
            circle(d, bx, by + 5.0, 2.1, ink)
    return base


def svg(state, p):
    c = p[("gray" if state == "idle" else "teal")]
    parts = []
    mask = ""
    if state in BADGE:
        bx, by, br = BADGE[state]
        mask = f'<mask id="m"><rect width="64" height="64" fill="#fff"/><circle cx="{bx}" cy="{by}" r="{br + HALO}" fill="#000"/></mask>'
    g_attr = ' mask="url(#m)"' if mask else ""
    dx, dy = polar(RING_R, DOT_ANGLE)
    parts.append(f'<g{g_attr}><circle cx="{CX}" cy="{CY}" r="{RING_R}" fill="none" stroke="{c}" stroke-width="{RING_W}"/><circle cx="{dx:.2f}" cy="{dy:.2f}" r="{DOT_R}" fill="{c}"/></g>')
    if state == "running":
        x0, y0 = polar(ARC_R, ARC_FROM)
        x1, y1 = polar(ARC_R, ARC_TO)
        parts.append(f'<path d="M{x0:.2f} {y0:.2f} A{ARC_R} {ARC_R} 0 0 1 {x1:.2f} {y1:.2f}" fill="none" stroke="{c}" stroke-width="{ARC_W}" stroke-linecap="round"/>')
    if state in BADGE:
        bx, by, br = BADGE[state]
        parts.append(f'<circle cx="{bx}" cy="{by}" r="{br}" fill="{p["amber"] if state == "needs" else p["red"]}"/>')
        if state == "error":
            parts.append(f'<rect x="{bx - 1.8}" y="{by - 6.2}" width="3.6" height="7.8" rx="1.6" fill="{p["ink"]}"/><circle cx="{bx}" cy="{by + 5.0}" r="2.1" fill="{p["ink"]}"/>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64" width="64" height="64">{mask}{"".join(parts)}</svg>\n'


def main():
    os.makedirs(PNG, exist_ok=True)
    for variant, p in PALETTE.items():
        for state in STATES:
            if variant != "mid":
                with open(os.path.join(ROOT, f"{variant}_{state}.svg"), "w", encoding="utf-8") as f:
                    f.write(svg(state, p))
            big = render(state, p)
            for size in SIZES[variant]:
                big.resize((size, size), Image.LANCZOS).save(os.path.join(PNG, f"{variant}_{size}_{state}.png"))
    if "--sheet" in sys.argv:
        sheet = Image.new("RGBA", (4 * 140, 2 * 70 + 20), (0, 0, 0, 0))
        for row, (variant, bg) in enumerate((("light", (255, 255, 255, 255)), ("dark", (32, 32, 36, 255)))):
            for i, state in enumerate(STATES):
                x = i * 140
                for j, size in enumerate((16, 20, 24, 32)):
                    im = Image.open(os.path.join(PNG, f"{variant}_{size}_{state}.png"))
                    tile = Image.new("RGBA", (size, size), bg)
                    tile.alpha_composite(im)
                    sheet.paste(tile, (x + [0, 20, 44, 72][j], row * 80 + 10))
        sheet = sheet.resize((sheet.width * 3, sheet.height * 3), Image.NEAREST)
        sheet.save(os.path.join(os.environ.get("TEMP", "."), "tray_sheet.png"))


main()
