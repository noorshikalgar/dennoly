"""Fills an EMPTY Dennoly with a believable family, for trying it out and for
screenshots: the family, and the people who work for the home. Never point
it at real data.

    python scripts/seed_demo.py [base-url]      (default http://127.0.0.1:8891)

Sign in afterwards as asha / demo-password-1 (admin) or rohan / demo-password-2.
"""

import http.cookiejar
import json
import sys
import urllib.request
import uuid
from datetime import date, timedelta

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

# Week offs as bits: Monday 1, Tuesday 2, Wednesday 4, ... Sunday 64.
SUN, TUE = 64, 2
EVERY_DAY_BUT_WED_SAT = 0b1111111 & ~(4 | 32)
helpers = [
    ("Sunita Jadhav", "maid", "98220 11223", "2024-06-03", "Comes at 7. Dishes, floors and dusting.",
     [("2024-06", "monthly", 500000, SUN, 2, None), ("2026-04", "monthly", 600000, SUN, 2, None)]),
    ("Lata Pawar", "cook", "98901 44556", "2025-01-06", "Breakfast and dinner. No onion on Tuesdays.",
     [("2025-01", "monthly", 800000, SUN, 2, 40000), ("2026-04", "monthly", 850000, SUN, 2, 40000)]),
    ("Ramesh Shinde", "driver", "97654 77889", "2025-08-01", None,
     [("2025-08", "monthly", 1500000, TUE, 2, 70000)]),
    ("Kavita", "cleaner", "", "2026-09-01", "Bathrooms and balcony, Wednesday and Saturday.",
     [("2026-09", "per_visit", 35000, EVERY_DAY_BUT_WED_SAT, 0, None)]),
]
ids = {}
for name, work, phone, start, note, terms in helpers:
    hid = str(uuid.uuid4())
    ids[name] = (hid, terms[-1][3])
    first, *changes = terms

    def t(row):
        return {"pay_kind": row[1], "amount": row[2], "week_offs": row[3], "paid_leaves": row[4], "extra_rate": row[5]}

    asha.call("PUT", f"/helpers/{hid}", {"name": name, "work": work, "phone": phone or None, "start_date": start,
                                         "note": note, "terms": t(first)})
    for row in changes:
        asha.call("PUT", f"/helpers/{hid}/terms/{row[0]}", t(row))


# Attendance: a few days that were not normal, last month and this month so far.
def working_days(offs, month_offset):
    t = date.today()
    first = (t.replace(day=1) - timedelta(days=1)).replace(day=1) if month_offset else t.replace(day=1)
    d, out = first, []
    while d.month == first.month and d < t:
        if not offs & (1 << d.weekday()):
            out.append(d)
        d += timedelta(days=1)
    return out


def off_days(offs, month_offset):
    t = date.today()
    first = (t.replace(day=1) - timedelta(days=1)).replace(day=1) if month_offset else t.replace(day=1)
    d, out = first, []
    while d.month == first.month and d < t:
        if offs & (1 << d.weekday()):
            out.append(d)
        d += timedelta(days=1)
    return out


def mark(name, day, kind, note=None):
    hid, _ = ids[name]
    asha.call("PUT", f"/helpers/{hid}/days/{day}", {"kind": kind, "note": note})


for back in (1, 0):
    sunita = working_days(ids["Sunita Jadhav"][1], back)
    lata = working_days(ids["Lata Pawar"][1], back)
    ramesh_off = off_days(ids["Ramesh Shinde"][1], back)
    if len(sunita) > 12:
        mark("Sunita Jadhav", sunita[4], "absent", "Fever")
        mark("Sunita Jadhav", sunita[5], "absent", "Fever")
        mark("Sunita Jadhav", sunita[11], "half")
    if back and len(sunita) > 18:
        mark("Sunita Jadhav", sunita[18], "absent", "Village wedding")
    if len(lata) > 8:
        mark("Lata Pawar", lata[8], "half", "Left early")
    if ramesh_off:
        mark("Ramesh Shinde", ramesh_off[0], "extra", "Airport drop")


# Money: Diwali bonuses last month, a loan for the driver, an advance for the maid.
today = date.today()
last_month_end = today.replace(day=1) - timedelta(days=1)
last_month = last_month_end.strftime("%Y-%m")
for name, bonus in [("Sunita Jadhav", 300000), ("Lata Pawar", 400000), ("Ramesh Shinde", 500000)]:
    hid, _ = ids[name]
    asha.call("PUT", f"/helpers/{hid}/money/{uuid.uuid4()}",
              {"kind": "bonus", "date": last_month_end.replace(day=10).isoformat(), "amount": bonus, "note": "Diwali"})
asha.call("PUT", f"/helpers/{ids['Ramesh Shinde'][0]}/money/{uuid.uuid4()}",
          {"kind": "loan", "date": last_month_end.replace(day=5).isoformat(), "amount": 2000000, "instalment": 400000,
           "note": "Bike repair"})
asha.call("PUT", f"/helpers/{ids['Sunita Jadhav'][0]}/money/{uuid.uuid4()}",
          {"kind": "advance", "date": today.replace(day=min(today.day, 10)).isoformat(), "amount": 100000, "note": "School fees"})
# Last month is settled: everyone who worked then was paid on its last day.
for name, (hid, _) in ids.items():
    try:
        asha.call("PUT", f"/helpers/{hid}/payouts/{last_month}", {"paid_on": last_month_end.isoformat(), "method": "upi" if name != "Kavita" else "cash"})
    except SystemExit:
        pass  # Not with the household last month.

print(f"Demo family ready at {BASE}: sign in as asha / demo-password-1 or rohan / demo-password-2.")
