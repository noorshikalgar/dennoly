"""Fills an EMPTY Dennoly with a believable family, for trying it out and for
screenshots. For now that is the family itself; helpers, attendance and
deliveries join as those sections are built. Never point it at real data.

    python scripts/seed_demo.py [base-url]      (default http://127.0.0.1:8891)

Sign in afterwards as asha / demo-password-1 (admin) or rohan / demo-password-2.
"""

import http.cookiejar
import json
import sys
import urllib.request

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8891").rstrip("/")


class Client:
    def __init__(self):
        self.opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def call(self, method, path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        req = urllib.request.Request(BASE + "/api" + path, data=data, method=method)
        if data is not None:
            req.add_header("content-type", "application/json")
        try:
            with self.opener.open(req) as res:
                text = res.read().decode()
                return json.loads(text) if text else None
        except urllib.error.HTTPError as e:
            raise SystemExit(f"{method} {path}: {e.code} {e.read().decode()}")


asha, rohan = Client(), Client()
if not asha.call("GET", "/setup")["needs_setup"]:
    raise SystemExit("This Dennoly already has accounts; the demo goes only into an empty one.")
me = asha.call("POST", "/setup", {"username": "asha", "display_name": "Asha Kulkarni", "password": "demo-password-1",
                                   "locale": "en", "household": "Kulkarni family"})
r = asha.call("POST", "/admin/users", {"username": "rohan", "display_name": "Rohan Kulkarni", "password": "demo-password-2"})
rohan.call("POST", "/auth/login", {"username": "rohan", "password": "demo-password-2"})
print(f"Demo family ready at {BASE}: sign in as asha / demo-password-1 or rohan / demo-password-2.")
