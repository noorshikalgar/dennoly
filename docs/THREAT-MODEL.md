# Threat model

What Dennoly protects, from whom, and how. Read this before putting Dennoly
on the internet. Each claim points to the check that tests it
([SECURITY-CHECKS.md](SECURITY-CHECKS.md)).

Dennoly is being built in phases ([PLAN.md](PLAN.md)). This document covers
what exists today (accounts, members, settings, backups) and states the rules
the coming sections must follow. Each section adds its own attacks to
`scripts/pentest.sh` before it is merged.

## What there is to protect

| Asset | Why it matters |
|---|---|
| **Helpers' and vendors' details** | Names, phone numbers, pay, advances and loans of people outside the family who never signed up for an app. Private to the household. |
| **The household's records** | Attendance, deliveries, slips and payments: when the house is empty (pauses for travel), who comes when. Private to the family. |
| **Accounts** | Passwords and sign-in sessions. Taking one over means reading and changing the household's data. |
| **Backups and exports** | Copies of the data outside the app: database snapshots (admins) and, later, CSV files. |
| **The server** | The computer Dennoly runs on, usually inside someone's home network. |

## Who might attack

| Who | Can do | Dennoly's answer |
|---|---|---|
| **A stranger on the internet** (only if Dennoly is exposed) | Send any request; guess passwords; try known web attacks | Everything needs a session; sign-in locks after 5 wrong passwords; strict input checks; HTTPS recommended |
| **A family member with a member account** | Use their own account fully; craft requests by hand | The server checks the role on every request, not just what the app shows |
| **A malicious website** the family visits | Make their browser send requests to Dennoly | SameSite cookies, JSON-only API, no CORS, Content-Security-Policy, no framing |
| **Someone who picks up an unlocked phone or a copied cookie** | Use an existing session | Sign out ends the session on the server; changing the password ends all other sessions |
| **Someone with the server's disk or a backup file** | Read the database directly | Out of reach for the app: protect the disk and backups (see below) |

Helpers and vendors never have accounts. What reaches them is a WhatsApp
message that a family member chooses to send.

## Trust boundaries

```
 phone / browser  ──(HTTPS or VPN, your choice)──▶  Dennoly server  ──▶  dennoly.db (one SQLite file)
   app code, offline cache, queued changes            API + checks          + backups/ folder
```

- **The browser is not trusted.** Everything the app hides is also refused by
  the server. A family member who edits requests by hand gets the same answers
  as the app gives them.
- **The server and its disk are trusted.** Whoever controls the computer
  controls the data. Dennoly does not encrypt the database at rest; use disk
  encryption on the server if that matters to you.
- **The family shares one household.** Every member sees the same helpers and
  deliveries; that is the point of the app. Roles separate who may *change*
  things: the admin manages accounts, settings and backups (and, once built,
  helpers' pay terms and reopening a paid month).

## Threats and what stops them

### Getting in

- **Guessing passwords.** Argon2 password hashes; after 5 wrong attempts a
  name is locked for 1 minute, then longer (up to 16 minutes). Different
  spellings of the same name count together. *Checks: brute force, lock holds.*
- **Finding out who has an account.** A wrong password and an unknown name get
  exactly the same answer, and take the same time (a real hash is checked
  either way). *Check: account fishing.*
- **Stealing a session.** The session cookie is `HttpOnly` (scripts cannot
  read it) and `SameSite=Lax`; it is stored on the server only as a hash.
  Signing out deletes it; changing a password deletes every other session;
  removing a member deletes theirs. *Checks: signed-out cookie, password change,
  removed member, forged cookie.*
- **Taking over a new server.** The first account becomes the admin; once one
  exists, setup is refused, so nobody can run it again. *Check: setup takeover.*

### Doing what only an admin may

- Account, setting and backup endpoints require the admin role on the server;
  a member cannot give themselves the role through their profile. *Checks: 8
  admin checks.*
- Coming with the sections: changing a helper's pay terms and reopening a paid
  month are admin-only; a paid month's slip is stored as it was sent and
  cannot be quietly rewritten.

### Tricks with input

- **SQL injection.** Every query uses bound parameters. *Check: SQL in a
  username.*
- **Stored scripts (XSS).** The API only returns JSON; the app renders text,
  never HTML; a strict Content-Security-Policy forbids inline and outside
  scripts. *Check: stored HTML in a name.*
- **WhatsApp links.** Messages are built as text and put into `wa.me` links
  with URL encoding; phone numbers are digits only. A name cannot turn a
  message into a link to somewhere else.
- **Huge or broken requests.** Bodies over 2 MB are refused before they are
  read; malformed JSON, control characters, overlong names and unknown
  languages are refused with a clear error, never a crash. *Checks: 3 MB body,
  malformed JSON, control characters, long name, language.*
- **Reading files on the server.** Backups are served only by exact snapshot
  names; anything else, including `..` tricks and `dennoly.db`, is "not found".
  *Checks: backup path tricks.*

### Attacks through the browser

- **Cross-site request forgery.** Cookies are `SameSite=Lax`, and the API only
  accepts JSON bodies, which an HTML form on another site cannot send.
  *Check: form post refused (415).*
- **Reading answers from another site.** No CORS headers are sent, so other
  sites' scripts cannot read Dennoly's answers. *Check: CORS.*
- **Framing (clickjacking).** `frame-ancestors 'self'` and `X-Frame-Options`.
  *Check: headers.*

### On shared phones

- The offline cache of API answers is deleted when you sign out, or when a
  session ends; changes waiting to be sent are deleted on sign-out, after a
  warning.
- Exports and database backups are never put in the offline cache.

## What Dennoly does not protect against

Be clear-eyed about these:

- **Plain HTTP on a network you do not trust.** Without HTTPS, anyone on the
  same Wi-Fi can read traffic, including the password as it is typed. Dennoly
  is meant for a home network; anywhere else, use HTTPS (Caddy) or a VPN
  (Tailscale) and set `DENNOLY_SECURE_COOKIES=true`.
- **A compromised server or a stolen backup.** The database and backups are
  not encrypted at rest. Protect the disk and keep backups somewhere safe.
- **A compromised phone or browser extension.** Something that controls the
  browser can do whatever the signed-in person can.
- **What happens after you press Send.** A slip sent on WhatsApp is in
  WhatsApp, under its rules, on the recipient's phone.
- **Denial of service.** A home server can be flooded; Dennoly limits only
  sign-in attempts.

## Reporting

Found a way around any of this? See [SECURITY.md](../SECURITY.md).
