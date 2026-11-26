"""Builds site/img/phones.png: the app on three phones, in English, Hindi and
Marathi, from the screenshots in site/img/<lang>/phone-home.png.

    python site/make-phones.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).parent
SHOTS = [HERE / "img" / lang / "phone-home.png" for lang in ("en", "hi", "mr")]
WIDTH = 420          # each phone's screen width in the strip
BEZEL = 14
RADIUS = 56
GAP = 48
PAD = 40

phones = []
for path in SHOTS:
    shot = Image.open(path).convert("RGB")
    h = round(shot.height * WIDTH / shot.width)
    shot = shot.resize((WIDTH, h), Image.LANCZOS)
    w, hh = WIDTH + 2 * BEZEL, h + 2 * BEZEL
    phone = Image.new("RGBA", (w, hh), (0, 0, 0, 0))
    body = Image.new("L", (w, hh), 0)
    ImageDraw.Draw(body).rounded_rectangle((0, 0, w - 1, hh - 1), RADIUS, fill=255)
    phone.paste((21, 24, 39, 255), (0, 0), body)
    screen = Image.new("L", shot.size, 0)
    ImageDraw.Draw(screen).rounded_rectangle((0, 0, shot.width - 1, shot.height - 1), RADIUS - BEZEL, fill=255)
    phone.paste(shot, (BEZEL, BEZEL), screen)
    phones.append(phone)

total_w = sum(p.width for p in phones) + GAP * (len(phones) - 1) + 2 * PAD
total_h = max(p.height for p in phones) + 2 * PAD
strip = Image.new("RGBA", (total_w, total_h), (0, 0, 0, 0))
x = PAD
for i, p in enumerate(phones):
    # The middle phone sits a little higher.
    y = PAD + (0 if i == 1 else 28)
    strip.alpha_composite(p, (x, min(y, total_h - p.height)))
    x += p.width + GAP
strip = strip.resize((total_w // 2, total_h // 2), Image.LANCZOS)
strip.save(HERE / "img" / "phones.png", optimize=True)
print("wrote site/img/phones.png", strip.size)
