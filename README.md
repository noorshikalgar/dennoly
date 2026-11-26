<div align="center">

<img src="web/static/icons/icon.svg" width="96" height="96" alt="Dennoly logo">

# Dennoly

**Helpers and home deliveries, settled every month.**

Keep track of the maid, the cook and the driver, the milk, the newspaper and the
ironing. Mark only the days that were different, and at month end Dennoly works
out what everyone is owed, shows the working, and sends it on WhatsApp.
On a computer you own, in English, हिंदी and मराठी.

[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-0369a1)](LICENSE)
![Rust](https://img.shields.io/badge/server-Rust-b7410e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit-ff3e00)
![Languages](https://img.shields.io/badge/languages-English%20%7C%20Hindi%20%7C%20Marathi-0369a1)
![Status](https://img.shields.io/badge/status-in%20development-b45309)

[What it does](#what-it-does) · [How month end works](#how-month-end-works) · [Roadmap](#roadmap) · [Try it](#try-the-foundation) · [Security](SECURITY.md)

</div>

> **Dennoly is being built, one tested phase at a time.** Done so far: the
> foundation (accounts, family members, languages, themes, the welcome tour,
> install-as-app, backups), helpers with their pay, attendance, advances,
> loans, the salary slip, deliveries with their bills, and month end. The
> release (Docker image, website, final audits) comes next. The
> [plan](docs/PLAN.md) has every phase and the exact month-end rules.

## Why Dennoly

Most city homes in India pay someone every month: a maid, a cook, a driver, the
milkman, the newspaper vendor, the ironing wala. And most settle it from memory,
a calendar on the fridge, or a notebook by the door.

Month end always brings the same questions. How many days did she take off? Was
the 14th a half day? How much of the advance is still to come back? How many
extra litres did we take when guests came? Getting it wrong costs money or,
worse, trust with someone you see every day.

Payroll software is built for companies. Milk-tracking apps want your phone
number and show ads. Dennoly is for the household: private, on your own server,
and it handles both kinds of regulars, people and deliveries, in one place.

## What it does

When it is complete (see the [roadmap](#roadmap)):

- **Everyone who helps at home.** Monthly salary or pay per visit, week offs,
  paid leaves, a rate for extra visits. Pay rises apply from the month you
  choose, and earlier months stay as they were.
- **Mark only what changed.** Every working day counts as present. On the
  **Today** screen you tap only when someone is absent, comes for half a day
  or does extra. A normal day takes zero taps.
- **Advances, loans and bonuses.** An advance comes off the next salary, a loan
  is repaid in instalments, and a Diwali bonus is added to the month's pay.
- **Milk, newspaper and more.** Set the usual quantity once. Change one day
  (guests: 2 litres), pause while you travel, and record a price rise from the
  day it happened. The bill adds itself up.
- **Month end without arguments.** Every helper's slip and every vendor's bill,
  with each day listed, so anyone can check it.
- **Send it on WhatsApp.** A clear slip in the person's language, straight to
  their chat or through the phone's share sheet. Then mark it paid.
- **For the whole family.** Everyone gets their own sign-in, and anyone can mark
  a day. It works offline and installs on Android and iPhone like an app.

## How month end works

The rules are written down in the [plan](docs/PLAN.md#month-end-rules) and are
tested case by case. Here is an example of a monthly helper:

| | |
|---|---|
| Salary | ₹6,000 a month, 2 paid leaves |
| November (30 days) | absent on 3 days, a half day on 1 |
| Leave taken | 3 + ½ = 3½ days |
| Unpaid | 3½ − 2 paid leaves = 1½ days → ₹6,000 ÷ 30 × 1½ = **₹300** |
| Advance taken on the 12th | **₹1,000** |
| **To pay** | ₹6,000 − ₹300 − ₹1,000 = **₹4,700** |

Week offs are always paid and never count as leave. Someone who joins or leaves
mid-month is paid for the days they were with you. Amounts are kept exactly, in
paise, and rounded to whole rupees only once, at the end.

## Roadmap

| Phase | What | State |
|---|---|---|
| 0 | Foundation: accounts, members, languages, themes, tour, install, offline, backups | ✅ Done |
| 1 | Helpers and their pay terms, raises from a month, the month's estimate | ✅ Done |
| 2 | Attendance: Today screen, month calendar, offline marking | ✅ Done |
| 3 | Advances, loans, bonuses; the salary slip; mark paid | ✅ Done |
| 4 | Deliveries: usual quantities, day changes, pauses, price history, the bill | ✅ Done |
| 5 | Month end: everything due, WhatsApp in their language, paid and pending, export | ✅ Done |
| 6 | Release: year view, full language review, Docker image, website | Next |

## Try the foundation

You need Rust 1.85+, Node 22+ with pnpm, and Python 3 for the test scripts. No
database server: Dennoly keeps everything in one SQLite file.

```bash
cargo run -p dennoly-server                             # API on http://127.0.0.1:8890
pnpm --dir web install
DENNOLY_API=http://127.0.0.1:8890 pnpm --dir web dev    # the app on http://localhost:5290
```

Open the app, choose your language, and create the first account. You become the
admin and can add your family. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) has
the sandbox (a second server for trying things without touching your data), the
production build and every check.

A Docker image for Portainer comes with the release (phase 6), like its sister
apps.

## Tested like it matters

Every phase is merged only when these pass against a real running server:

- `scripts/smoke.sh`: the app used the way a family would, every answer checked.
- `scripts/pentest.sh`: attacker-style checks (sessions, roles, bad input,
  headers), explained in [docs/SECURITY-CHECKS.md](docs/SECURITY-CHECKS.md).
- `scripts/restore-drill.sh`: takes a backup, starts a second server on it, and
  checks both hold the same household.

What Dennoly protects and from whom is in the
[threat model](docs/THREAT-MODEL.md). To report a problem privately, see
[SECURITY.md](SECURITY.md).

## The nnoly family

Small, private apps for Indian families, each on your own server:

- **[Fennoly](https://github.com/noorshikalgar/fennoly)**: the family's files,
  photos and documents.
- **[Pennoly](https://github.com/noorshikalgar/pennoly)**: the family's money,
  bills and grocery lists.
- **Dennoly**: the people and deliveries that keep the home running.

## Built with

Rust (Axum, Tokio, SQLx with SQLite), SvelteKit with Svelte 5, Tailwind CSS 4,
Lucide icons, and @vite-pwa for the installable, offline app.

## Licence

[AGPL-3.0](LICENSE). Use it, change it, host it for your family. If you offer a
changed version to others over a network, share your changes too.
