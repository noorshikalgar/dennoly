"""Generates Dennoly's app icons from its mark: a house with a tick in it and
a small morning sun, on a sky-blue tile. The tick is "everyone came, all
delivered"; the sun is the daily round of milk and newspaper.

The mark is drawn on a 64-unit grid (same shapes as Logo.svelte and
static/icons/icon.svg) and rendered at 4x, then scaled down for smooth edges.

Run: python web/scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "static"
ICONS = OUT / "icons"
ICONS.mkdir(parents=True, exist_ok=True)

TILE = "#0369A1"
HOUSE = "#E0F2FE"
TICK = "#0369A1"
SUN = "#FCD34D"

HOUSE_PTS = [(17, 31), (32, 17), (47, 31), (47, 50), (17, 50)]
TICK_PTS = [(24.5, 38.5), (30, 44), (39.5, 34)]
SUN_C, SUN_R = (48, 15), 5

SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="15" fill="#0369A1"/>
  <circle cx="48" cy="15" r="5" fill="#FCD34D"/>
  <path d="M17 31L32 17L47 31V50H17Z" fill="#E0F2FE" stroke="#E0F2FE" stroke-width="2" stroke-linejoin="round"/>
  <path d="M24.5 38.5L30 44L39.5 34" fill="none" stroke="#0369A1" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
"""


def render(size: int, *, rounded: bool, mark_scale: float = 1.0) -> Image.Image:
    """Draws the icon. `mark_scale` < 1 shrinks the mark (maskable safe zone)."""
    s = size * 4
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    if rounded:
        draw.rounded_rectangle((0, 0, s - 1, s - 1), radius=s * 15 / 64, fill=TILE)
    else:
        draw.rectangle((0, 0, s, s), fill=TILE)
    unit = s / 64 * mark_scale
    offset = (s - 64 * unit) / 2

    def p(x, y):
        return (offset + x * unit, offset + y * unit)

    def dot(x, y, d, fill):
        draw.ellipse((x - d / 2, y - d / 2, x + d / 2, y + d / 2), fill=fill)

    cx, cy = p(*SUN_C)
    r = SUN_R * unit
    draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=SUN)

    # The house, with the 2-unit round stroke the SVG uses to soften corners.
    pts = [p(*pt) for pt in HOUSE_PTS]
    draw.polygon(pts, fill=HOUSE)
    edge = 2 * unit
    draw.line(pts + [pts[0]], fill=HOUSE, width=round(edge), joint="curve")
    for x, y in pts:
        dot(x, y, edge, HOUSE)

    tick = [p(*pt) for pt in TICK_PTS]
    w = 3.6 * unit
    draw.line(tick, fill=TICK, width=round(w), joint="curve")
    for x, y in (tick[0], tick[-1]):
        dot(x, y, w, TICK)
    return img.resize((size, size), Image.LANCZOS)


for px in (192, 512):
    render(px, rounded=True).save(ICONS / f"icon-{px}.png")
# Maskable icons are cropped to a circle or squircle by Android: full-bleed
# background, mark inside the 80% safe zone.
render(512, rounded=False, mark_scale=0.78).save(ICONS / "maskable-512.png")
# iOS adds its own rounded corners and dislikes transparency.
render(180, rounded=False).save(ICONS / "apple-touch-icon.png")
render(64, rounded=True).save(OUT / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64)])
(ICONS / "icon.svg").write_text(SVG, encoding="utf-8", newline="\n")
print("icons written to", ICONS)
