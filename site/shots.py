"""Takes the website's screenshots of the demo household, in one language.

    python site/shots.py <base-url> <lang>

Start an empty Dennoly, fill it with `python scripts/seed_demo.py <base-url>`,
then run this once per language (en, hi, mr). Writes WebP files to
site/img/<lang>/, and phones.webp (the same screen in three languages) once
all three are there. Needs Playwright and Pillow.
"""

import io
import os
import sys
from pathlib import Path

from PIL import Image, ImageDraw
from playwright.sync_api import sync_playwright

base, lang = sys.argv[1].rstrip("/"), sys.argv[2]
HERE = Path(__file__).parent
OUT = HERE / "img" / lang
OUT.mkdir(parents=True, exist_ok=True)
chrome = os.path.join(os.environ.get("LOCALAPPDATA", ""), "ms-playwright", "chromium-1217", "chrome-win64", "chrome.exe")


def save(png: bytes, name: str, width: int | None = None):
    img = Image.open(io.BytesIO(png)).convert("RGB")
    if width and img.width > width:
        img = img.resize((width, round(img.height * width / img.width)), Image.LANCZOS)
    img.save(OUT / f"{name}.webp", "WEBP", quality=84, method=6)
    print("wrote", lang, name)


def capture(ctx, path, name, prep=None, width=None):
    page = ctx.new_page()
    page.goto(base + path)
    page.wait_for_load_state("networkidle")
    page.wait_for_timeout(1000)
    if prep:
        prep(page)
        page.wait_for_timeout(800)
    save(page.screenshot(), name, width)
    page.close()


def last_month(title):
    """Steps a calendar back a month: early in a month, last month is the interesting one."""
    def go(page):
        page.locator(title).locator("xpath=preceding-sibling::button").click()
        page.wait_for_timeout(900)
        page.evaluate(f"document.querySelector('{title}').scrollIntoView({{block: 'start'}}); window.scrollBy(0, -80)")
    return go


def open_slip(page):
    last_month("#cal-title")(page)
    page.locator("#slip-title").scroll_into_view_if_needed()
    page.locator("#slip-title").locator("xpath=ancestor::section").locator(".btn-outline").first.click()


def scroll_to(sel):
    return lambda page: page.evaluate(f"document.querySelector('{sel}').scrollIntoView({{block: 'start'}}); window.scrollBy(0, -80)")


with sync_playwright() as p:
    browser = p.chromium.launch(executable_path=chrome if os.path.exists(chrome) else None)
    for kind, opts in [("desktop", dict(viewport={"width": 1280, "height": 800}, device_scale_factor=1.25)),
                       ("phone", dict(viewport={"width": 390, "height": 844}, device_scale_factor=2, is_mobile=True, has_touch=True))]:
        ctx = browser.new_context(color_scheme="light", locale={"en": "en-IN", "hi": "hi-IN", "mr": "mr-IN"}[lang], **opts)
        ctx.add_init_script(f"try {{ localStorage.setItem('dennoly-theme','light'); localStorage.setItem('dennoly-locale','{lang}'); }} catch (e) {{}}")
        assert ctx.request.post(base + "/api/auth/login", data={"username": "asha", "password": "demo-password-1"}).ok
        ctx.request.patch(base + "/api/me", data={"locale": lang, "theme": "light", "tour_seen": True, "checklist_hidden": True})
        sunita = next(h["id"] for h in ctx.request.get(base + "/api/helpers").json() if h["name"] == "Sunita Jadhav")
        milk = next(d["id"] for d in ctx.request.get(base + "/api/deliveries").json() if d["kind"] == "milk")
        if kind == "desktop":
            capture(ctx, "/", "home")
            capture(ctx, "/helpers", "helpers")
            capture(ctx, f"/helpers/{sunita}", "calendar", prep=last_month("#cal-title"))
            capture(ctx, f"/helpers/{sunita}", "slip", prep=open_slip)
            capture(ctx, "/deliveries", "deliveries")
            capture(ctx, f"/deliveries/{milk}", "milk", prep=last_month("#dcal-title"))
            capture(ctx, "/month-end", "month-end")
            capture(ctx, "/year", "year")
            capture(ctx, "/admin", "members")
        else:
            capture(ctx, "/", "phone-home", width=600)
            capture(ctx, f"/helpers/{sunita}", "phone-slip", prep=open_slip, width=600)
            capture(ctx, f"/deliveries/{milk}", "phone-milk", prep=last_month("#dcal-title"), width=600)
            ctx.request.patch(base + "/api/me", data={"tour_seen": False})
            capture(ctx, "/", "phone-tour", prep=lambda pg: [pg.locator("[role=dialog] .btn-primary").click() for _ in range(2)], width=600)
            ctx.request.patch(base + "/api/me", data={"tour_seen": True})
        ctx.close()
    browser.close()


def phones(shots: list[Path], target: Path):
    """Phone screenshots side by side in phone frames, the middle one raised."""
    width, bezel, radius, gap, pad = 420, 14, 56, 48, 40
    frames = []
    for path in shots:
        shot = Image.open(path).convert("RGB")
        shot = shot.resize((width, round(shot.height * width / shot.width)), Image.LANCZOS)
        w, h = width + 2 * bezel, shot.height + 2 * bezel
        frame = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        body = Image.new("L", (w, h), 0)
        ImageDraw.Draw(body).rounded_rectangle((0, 0, w - 1, h - 1), radius, fill=255)
        frame.paste((21, 24, 39, 255), (0, 0), body)
        screen = Image.new("L", shot.size, 0)
        ImageDraw.Draw(screen).rounded_rectangle((0, 0, shot.width - 1, shot.height - 1), radius - bezel, fill=255)
        frame.paste(shot, (bezel, bezel), screen)
        frames.append(frame)
    strip = Image.new("RGBA", (sum(f.width for f in frames) + gap * (len(frames) - 1) + 2 * pad, max(f.height for f in frames) + 2 * pad + 28), (0, 0, 0, 0))
    x = pad
    for i, f in enumerate(frames):
        strip.alpha_composite(f, (x, pad + (0 if i == 1 else 28)))
        x += f.width + gap
    strip = strip.resize((1400, round(strip.height * 1400 / strip.width)), Image.LANCZOS)
    strip.save(target, "WEBP", quality=86, method=6)
    print("wrote", target.relative_to(HERE))


# The same screen in three languages, and three screens in this language.
phones([OUT / "phone-home.webp", OUT / "phone-slip.webp", OUT / "phone-milk.webp"], OUT / "phones.webp")
homes = [HERE / "img" / l / "phone-home.webp" for l in ("en", "hi", "mr")]
if all(h.exists() for h in homes):
    phones(homes, HERE / "img" / "phones-languages.webp")
