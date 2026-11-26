# What the security checks test

Dennoly is tested two ways, both against a real running server (the sandbox,
or the release Docker image, never real data):

- **`scripts/smoke.sh`** (200 checks) uses the app the way a family would and
  checks every answer: setup, members, helpers and pay changes, attendance,
  advances and loans, slips and the locks of paid months, deliveries and their
  bills, month end, the export, the year, backups.
- **`scripts/pentest.sh`** (131 checks) behaves like an attacker. It signs in
  as "Alice" (a member) and "Mallory" (a family member with bad intentions)
  and tries to get past each protection in the [threat model](THREAT-MODEL.md).
  A pass means the attack was refused the right way; a failure prints `HOLE`.

A third script, **`scripts/restore-drill.sh`**, proves backups restore: it
takes a backup through the API, starts a second server on that file and checks
both hold the same family, helpers, attendance, money, paid slips and bills.

Run them yourself:

```bash
scripts/reset-test.sh && <start the sandbox server> && scripts/smoke.sh && scripts/pentest.sh
```

## The 131 attacks, grouped

| Group | Checks | What is tried | What must happen |
|---|---|---|---|
| **No session** | 11 | Every kind of request (profile, members, progress, password, accounts, settings, backups) without signing in, and with a made-up session cookie | 401, nothing read or changed |
| **Signing in and sessions** | 11 | Wrong passwords; an unknown name (to learn who has an account); 5 guesses then the right password; the same name in capitals with spaces; the cookie's flags; running setup again; a copied cookie after a password change and after signing out; a password change without the old one | Same answer for wrong password and unknown name; locked after 5 (429); cookie `HttpOnly` + `SameSite=Lax`; setup refused (409); old sessions dead (401); the current password required |
| **Member as admin** | 8 | A member lists, adds, changes and removes accounts; changes household settings; lists and takes backups; sets `"role":"admin"` on their own profile | 403 every time; role unchanged |
| **Bad input** | 13 | SQL in a username; control characters in names; a 300-character name; a path as a language; broken JSON; a form post instead of JSON; ids that are not UUIDs or do not exist; a 3 MB body; HTML in a name; `..` and the live database as backup names | 400/404/413/415, never 500; stored HTML comes back as JSON data |
| **Helpers** | 20 | Without a session; a member adds, renames, gives a raise, undoes a pay change, removes a helper; amounts beyond the limit or beyond 64 bits, fractional, negative leaves, week offs beyond a week; SQL and paths in months; long notes, control characters, a phone number with a link hidden in it; HTML as a name | 401 / 403; the helper and her pay unchanged; 400/422 for bad values |
| **Attendance** | 13 | Without a session; SQL and paths in a day; a helper filter that is not a UUID; unknown kinds; a kind that is a list; control characters in a note; a far-away year; a member marking a day (allowed) | 401; 400/404/422; who marked a day is kept |
| **Money and slips** | 17 | Without a session; a member gives an advance, removes it, marks a month paid, reopens it; **reusing an advance's id under another helper**, or removing it through one; amounts beyond the limit, negative amounts and instalments; SQL in months and paid dates | 401 / 403; 409 for another helper's id; the advance unchanged; 400/422 |
| **Deliveries** | 20 | Without a session; a member adds a delivery, changes its price, renames it, pays its bill, removes it; changing a day and pausing (allowed); **moving a pause to another item by its id**; negative or huge quantities, delivery days beyond a week, a price beyond the limit; SQL in days and months; control characters in a vendor's name; HTML as a name | 401 / 403; 409 for another item's id; 400/422; JSON data |
| **Month end and export** | 6 | Export without a session; SQL in an export month; a hundred years at once; a slip language that is not one of ours; a member changing a slip language; caching of the export | 401; 400; 403; `Cache-Control: no-store` |
| **Headers and edges** | 9 | Response headers; another website's origin; an unknown API path; a wrong method | `nosniff`, `SAMEORIGIN`, `frame-ancestors 'self'`, `same-origin` referrer, permissions policy; no CORS; a JSON 404; 405 |
| **Removed members** | 3 | The admin removes Mallory; Mallory uses his old session; tries to sign in again | Session dead; sign-in refused |

## What the smoke test covers about money

Beyond the attacks, the smoke test checks that the sums are right and that paid
months cannot change:

- the README's slip (₹4,700), loans in instalments, bonuses, joining and leaving
  mid-month, pay per visit, a last slip that takes back the rest of a loan;
- a delivery bill with guests, a skipped day, a price rise and a trip (₹1,601);
- after paying: that month's attendance, a pay change into it, a bonus in it,
  removing an advance taken back in it, changing a loan being repaid, start and
  end dates inside it, a delivery day, a pause, a price change, a new unit or a
  different kind of price are all refused (409) until an admin reopens it;
- the CSV export defuses a name written as a spreadsheet formula.

## Adding a check

When you fix a security problem, add the attack to `scripts/pentest.sh` first,
watch it print `HOLE`, then fix it and watch it pass.
