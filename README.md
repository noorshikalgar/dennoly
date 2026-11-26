<div align="center">

<img src="web/static/icons/icon.svg" width="96" height="96" alt="Dennoly logo">

# Dennoly

**Helpers and home deliveries, settled every month.**

Keep track of the maid, the cook and the driver, the milk, the newspaper and the
ironing. Mark only the days that were different, and at month end Dennoly works
out what everyone is owed, shows the working, and sends it on WhatsApp in their
own language. On a computer you own, in English, हिंदी and मराठी.

[![Tests](https://github.com/noorshikalgar/dennoly/actions/workflows/test.yml/badge.svg)](https://github.com/noorshikalgar/dennoly/actions/workflows/test.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-0369a1)](LICENSE)
![Rust](https://img.shields.io/badge/server-Rust-b7410e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit-ff3e00)
![Languages](https://img.shields.io/badge/languages-English%20%7C%20Hindi%20%7C%20Marathi-0369a1)

[Website](https://noorshikalgar.github.io/dennoly/) · [हिंदी](https://noorshikalgar.github.io/dennoly/hi/) · [मराठी](https://noorshikalgar.github.io/dennoly/mr/) · [Features](#what-it-does) · [Install](#install) · [Security](SECURITY.md)

<img src="site/img/en/home.png" width="860" alt="Dennoly's home screen: today's helpers with one tap for absent, half day or extra, and today's deliveries">

</div>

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

### Everyone who helps at home
- Maid, cook, driver, cleaner, nanny, gardener, watchman: **monthly salary or
  pay per visit**, week offs on any days, paid leaves, a rate for extra visits.
- **Raises from a month you choose**; earlier months keep the pay they had.
- One tap to **call** or open their **WhatsApp** chat. A note for the details
  ("comes at 7, dishes and floors").

### Mark only what changed
- Every working day counts as present. The **Today** card on Home lists who is
  expected, with one tap for **absent**, **half day** or **extra**. A normal day
  takes no taps.
- A **month calendar** for each helper, notes on days, leave told in advance,
  and the leave so far counted against the paid leaves as you go.
- Works **offline**: marks are kept on the phone and sent when it is back online.

### Advances, loans and bonuses
- An **advance** comes off this month's pay (or the next), a **loan** comes back
  in instalments, a **Diwali bonus** is added, a one-off **deduction** taken off.
- Everything still owed is always in view, with how much is left on each loan.

### Milk, newspaper and more
- Milk, curd, newspaper, ironing, the water can, flowers, eggs, bread: a usual
  quantity on chosen days, a price **per unit** or **for the month**.
- **Guests came**: tap + on today. A day **skipped**, a trip **paused**, and
  **"Going away"** pauses every delivery at once.
- **The milk went up on the 16th**: the days before keep the old price. Half
  litres and quarter kilos stay exact.

### Month end
- **One screen** with every salary slip and every delivery bill of the month,
  what is paid and what is still to pay, and a badge while last month has
  something unpaid.
- **Send on WhatsApp** in the helper's or vendor's own language, with the days
  behind it. **Mark paid** (cash, UPI or bank) and the month **locks**, so a paid
  slip can never change quietly. An admin can reopen it.
- **Download what was paid** as a spreadsheet, a month or a year at a time, to
  add to [Pennoly](https://github.com/noorshikalgar/pennoly) or your own accounts.
- **The year** at a glance: each helper's pay and leave, each delivery's bills
  and quantities, month by month.

### For the whole family
- Everyone signs in on their own phone and anyone can mark a day; the admin
  adds people, changes pay and pays.
- **English, हिंदी and मराठी**, chosen before anything else on first use, and a
  short welcome tour. Light, dark and saffron themes.

<table>
<tr>
<td align="center"><img src="site/img/en/phone-calendar.png" width="230" alt="A helper's month on a calendar"><br><sub>A helper's month</sub></td>
<td align="center"><img src="site/img/mr/phone-slip.png" width="230" alt="A salary slip ready to send, in Marathi"><br><sub>The slip, in her language</sub></td>
<td align="center"><img src="site/img/en/phone-milk.png" width="230" alt="The milk's month, day by day"><br><sub>The milk, day by day</sub></td>
</tr>
</table>

## How month end works

The rules are written down in the [plan](docs/PLAN.md#month-end-rules) and tested
case by case in `dennoly-core`. A monthly helper, for example:

| | |
|---|---|
| Salary | ₹6,000 a month, 2 paid leaves |
| November (30 days) | absent on 3 days, a half day on 1 |
| Leave taken | 3 + ½ = 3½ days |
| Unpaid | 3½ − 2 paid leaves = 1½ days → ₹6,000 ÷ 30 × 1½ = **₹300** |
| Advance taken on the 12th | **₹1,000** |
| **To pay** | ₹6,000 − ₹300 − ₹1,000 = **₹4,700** |

- **Week offs** are always paid and never count as leave.
- **Joining or leaving mid-month** is paid by the day. When someone leaves,
  their last slip takes back everything still owed on advances and loans.
- **When more comes off than was earned**, nothing is paid and the rest comes off
  next month's pay.
- **Rounding:** amounts are kept exactly, in paise, and rounded to whole rupees
  only once, at the end.

## On your phone

Dennoly is a web app you install: it opens from the home screen like any app.

- **Android:** open Dennoly in Chrome and tap "Install app" (or the menu, then
  "Add to Home screen").
- **iPhone:** open it in Safari, tap Share, then "Add to Home Screen".

Installing needs a secure address (https), or the server's address on your own
network. The app opens without a connection, and marks made offline are sent
once it is back.

## Install

### With Portainer (or any Docker UI)

1. In Portainer, go to **Stacks → Add stack**.
2. Paste [`deploy/portainer-stack.yml`](deploy/portainer-stack.yml) and deploy.
3. Open `http://<server>:8890`, choose your language, and create the first
   account. You become the admin and can add your family.

### With Docker Compose

```bash
git clone https://github.com/noorshikalgar/dennoly
cd dennoly
docker compose -f deploy/docker-compose.yml up -d
```

The image is about 140 MB, runs as an ordinary user, and keeps everything in
one SQLite file in `/data`. Dates follow `TZ` (India by default), which decides
what "today" is.

### Outside your home network

Put Dennoly behind HTTPS (Caddy, or your router's reverse proxy) or a VPN such as
Tailscale, and set `DENNOLY_SECURE_COOKIES=true`. Plain HTTP is only for a home
network you trust.

### Without Docker

You need Rust 1.85+ and Node 22+ with pnpm. [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
has the commands, the sandbox for trying things safely, and every check.

## First steps

1. **Choose your language** and create the admin account.
2. **Add your helpers**: their work, phone, pay, week offs and paid leaves.
3. **Add your deliveries**: the milk, the newspaper, the usual quantity and price.
4. **Add your family** so everyone can mark days from their own phone.
5. **Install it on your phone**. The getting-started card on Home ticks each step off.

## Backups and restoring

Dennoly copies the whole database every 24 hours (`DENNOLY_BACKUP_HOURS`) and
keeps the last 14 (`DENNOLY_BACKUP_KEEP`). An admin can take and download a
backup at any time from **Family members → Backups**.

To restore, stop Dennoly, put the backup in the data folder as `dennoly.db`, and
start it again. `scripts/restore-drill.sh` proves this works: it takes a backup
through the API, starts a second server on it, and checks that both hold the
same family, helpers, attendance, money, paid slips and delivery bills.

## Tested like it matters

Every change is merged only when these pass against a real running server, and
the release image is tested the same way:

- `scripts/smoke.sh`: **200 checks** that use the app the way a family would and
  check every answer, including the month-end sums and the locks.
- `scripts/pentest.sh`: **131 attacker-style checks** (sessions, roles, locked
  months, ids reused across helpers, bad input, CSV formulas, headers),
  explained in [docs/SECURITY-CHECKS.md](docs/SECURITY-CHECKS.md).
- `scripts/restore-drill.sh`: a real restore.
- Unit tests for every month-end rule in Rust, and for the app's own logic.

What Dennoly protects and from whom is in the [threat model](docs/THREAT-MODEL.md).
To report a problem privately, see [SECURITY.md](SECURITY.md).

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
