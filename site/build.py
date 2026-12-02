"""Builds Dennoly's website: one page per language from one template.

    python site/build.py [out-dir]        (default site/_build)

English is at /, Hindi at /hi/ and Marathi at /mr/, so a link can be shared
in the reader's language. Every language must have every string.
"""

import html
import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).parent
OUT = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "_build"
SITE = "https://noorshikalgar.github.io/dennoly"
LANGS = ["en", "hi", "mr"]
NAME = '<span translate="no">Dennoly</span>'
ATTRIBUTE_KEYS = {"title", "description", "og_locale", "nav_label"}
# Taken by site/shots.py for every language.
SHOTS = ["home", "phones", "calendar", "slip", "milk", "deliveries", "month-end", "year", "members"]

template = (HERE / "template.html").read_text(encoding="utf-8")
strings = json.loads((HERE / "strings.json").read_text(encoding="utf-8"))
keys = set(strings["en"])
for lang in LANGS:
    missing, extra = keys - set(strings[lang]), set(strings[lang]) - keys
    assert not missing and not extra, f"{lang}: missing {sorted(missing)}, extra {sorted(extra)}"

# Empty the folder rather than delete it (a preview server may be serving it).
OUT.mkdir(parents=True, exist_ok=True)
for old in OUT.iterdir():
    shutil.rmtree(old) if old.is_dir() else old.unlink()
shutil.copy(HERE / "style.css", OUT / "style.css")
shutil.copytree(HERE / "img", OUT / "img", ignore=shutil.ignore_patterns("*.png"))
# The logo comes from the app itself, so the two never drift apart.
for icon in ["icon.svg", "icon-192.png"]:
    shutil.copy(HERE.parent / "web" / "static" / "icons" / icon, OUT / "img" / icon)
(OUT / ".nojekyll").write_text("")

for lang in LANGS:
    sub = "" if lang == "en" else f"{lang}/"
    # Plain text is escaped. "_list" values are bullet points separated by
    # "|"; "_html" values are our own markup (a link, bold) and go in as is.
    values = {}
    for k, v in strings[lang].items():
        if k.endswith("_list"):
            values[k] = "".join(f"<li>{html.escape(item.strip())}</li>" for item in v.split("|"))
        elif k.endswith("_html"):
            values[k] = v
        else:
            values[k] = html.escape(v)
    # Translation tools (Chrome's "translate this page") turn the name into
    # a word; mark it as not to be translated wherever it is text.
    # Values used inside attributes (title, description, alt) stay plain.
    for k, v in values.items():
        if k not in ATTRIBUTE_KEYS and not k.startswith("alt_") and not k.endswith("_html"):
            values[k] = v.replace("Dennoly", NAME)
    values.update(
        lang=lang,
        root="" if lang == "en" else "../",
        lang_path=sub,
        path=f"/{sub}",
        site=SITE,
        **{f"current_{l}": 'aria-current="page"' if l == lang else "" for l in LANGS},
    )

    def fill(m):
        key = m.group(1)
        if key not in values:
            raise SystemExit(f"template uses {{{{{key}}}}}, which has no value")
        return values[key]

    page = re.sub(r"\{\{(\w+)\}\}", fill, template)
    target = OUT / sub / "index.html"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(page, encoding="utf-8")
    for shot in SHOTS:
        assert (HERE / "img" / lang / f"{shot}.webp").exists(), f"missing screenshot img/{lang}/{shot}.webp (run site/shots.py)"
    print(f"wrote {target.relative_to(OUT)}")
