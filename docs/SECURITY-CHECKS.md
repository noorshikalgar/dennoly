# What the security checks test

Dennoly is tested two ways, both against a real running server (the sandbox,
never real data):

- **`scripts/smoke.sh`** (42 checks) uses the app the way a family would and
  checks every answer: setup, signing in, profiles, members, roles, backups.
- **`scripts/pentest.sh`** (55 checks) behaves like an attacker. It signs in
  as "Alice" (a member) and "Mallory" (a family member with bad intentions)
  and tries to get past each protection in the [threat model](THREAT-MODEL.md).
  A pass means the attack was refused the right way; a failure prints `HOLE`.

A third script, **`scripts/restore-drill.sh`**, proves backups restore: it
takes a backup through the API, starts a second server on that file and checks
both hold the same family.

Run them yourself:

```bash
scripts/reset-test.sh && <start the sandbox server> && scripts/smoke.sh && scripts/pentest.sh
```

These counts cover the foundation (Phase 0). Every section that follows
(helpers, attendance, deliveries, month end) adds its own attacks here before
it is merged.

## The 55 attacks, grouped

| Group | Checks | What is tried | What must happen |
|---|---|---|---|
| **No session** | 11 | Every kind of request (profile, members, progress, password, accounts, settings, backups) without signing in, and with a made-up session cookie | 401, nothing read or changed |
| **Signing in and sessions** | 11 | Wrong passwords; an unknown name (to learn who has an account); 5 guesses then the right password; the same name in capitals with spaces; reading the cookie's flags; running first-time setup again; a copied cookie after a password change and after signing out; changing a password without the old one | Same answer for wrong password and unknown name; locked after 5 (429), whatever the spelling; cookie `HttpOnly` + `SameSite=Lax`; setup refused (409); old sessions dead (401), the current one kept; the current password required |
| **Member as admin** | 8 | A member lists, adds, changes and removes accounts; changes household settings; lists and takes backups; sets `"role":"admin"` on their own profile | 403 every time; role unchanged |
| **Bad input** | 13 | SQL in a username; control characters in a name and in the family name; a 300-character name; a path as a language; broken JSON; a form post instead of JSON; an id that is not a UUID; an account that does not exist; a 3 MB body; HTML in a name; `..` in a backup name; the live database as a backup name | 400/404/413/415, never 500; stored HTML comes back as JSON data |
| **Headers and edges** | 9 | Response headers; a request from another website's origin; an unknown API path; a wrong method | `nosniff`, `SAMEORIGIN`, `frame-ancestors 'self'`, `same-origin` referrer, permissions policy; no CORS; a JSON 404; 405 |
| **Removed members** | 3 | The admin removes Mallory; Mallory uses his old session; tries to sign in again | Session dead; sign-in refused |

## Adding a check

When you fix a security problem, add the attack to `scripts/pentest.sh` first,
watch it print `HOLE`, then fix it and watch it pass.
